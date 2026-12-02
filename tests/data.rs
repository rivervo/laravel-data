//! A port of the PHP package's `DataTest`, `PartialsTest` and resource tests, where they map.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::http::Request;
use laravel::testing::prelude::*;
use laravel_data::{Data, DataCollection, DataConfig, DataServiceProvider, Lazy, Optional};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongData {
    pub title: String,
    pub artist: String,
}

impl Data for SongData {}

#[derive(Debug, Clone, Serialize)]
pub struct LazySongData {
    pub title: Lazy<String>,
    pub artist: Lazy<String>,
}

impl Data for LazySongData {}

#[derive(Debug, Clone, Serialize)]
pub struct AlbumData {
    pub title: String,
    pub songs: Lazy<Vec<LazySongData>>,
}

impl Data for AlbumData {
    fn allowed_request_includes() -> Option<Vec<&'static str>> {
        Some(vec!["songs"])
    }
}

fn song(title: &str, artist: &str) -> LazySongData {
    let (title, artist) = (title.to_owned(), artist.to_owned());
    LazySongData {
        title: Lazy::create(move || title.clone()),
        artist: Lazy::create(move || artist.clone()),
    }
}

fn album(calls: Arc<AtomicUsize>) -> AlbumData {
    AlbumData {
        title: "Together Forever".to_owned(),
        songs: Lazy::create(move || {
            calls.fetch_add(1, Ordering::SeqCst);
            vec![
                song("Never Gonna Give You Up", "Rick Astley"),
                song("Giving Up on Love", "Rick Astley"),
            ]
        }),
    }
}

#[test]
fn it_can_create_a_resource() {
    let song = SongData::from_value(json!({ "title": "Never Gonna Give You Up", "artist": "Rick Astley" })).unwrap();
    assert_eq!(
        Value::Object(song.to_array()),
        json!({ "title": "Never Gonna Give You Up", "artist": "Rick Astley" })
    );
    assert!(SongData::from_value(json!({ "title": "missing artist" })).is_err());
    let songs = SongData::collect([json!({ "title": "a", "artist": "b" })]).unwrap();
    assert_eq!(songs.len(), 1);
}

#[test]
fn lazy_properties_are_left_out_until_included() {
    let calls = Arc::new(AtomicUsize::new(0));
    assert_eq!(
        Value::Object(album(calls.clone()).to_array()),
        json!({ "title": "Together Forever" })
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0, "the closure must not run");

    let included = album(calls.clone()).include(["songs"]).to_value();
    assert_eq!(included, json!({ "title": "Together Forever", "songs": [{}, {}] }));
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let nested = album(calls.clone()).include(["songs.title"]).to_value();
    assert_eq!(nested["songs"][0], json!({ "title": "Never Gonna Give You Up" }));

    let grouped = album(calls.clone()).include(["songs.{title, artist}"]).to_value();
    assert_eq!(
        grouped["songs"][1],
        json!({ "title": "Giving Up on Love", "artist": "Rick Astley" })
    );

    let all = album(calls).include(["songs.*"]).to_value();
    assert_eq!(all["songs"][0]["artist"], json!("Rick Astley"));
}

#[derive(Debug, Clone, Serialize)]
pub struct DefaultIncludedData {
    pub name: String,
    pub conditional: Lazy<String>,
    pub hidden_conditional: Lazy<String>,
    pub default_included: Lazy<String>,
}

impl Data for DefaultIncludedData {}

fn default_included() -> DefaultIncludedData {
    DefaultIncludedData {
        name: "Ruben".to_owned(),
        conditional: Lazy::when(|| true, || "shown".to_owned()),
        hidden_conditional: Lazy::when(|| false, || "hidden".to_owned()),
        default_included: Lazy::create(|| "default".to_owned()).default_included(),
    }
}

#[test]
fn conditional_and_default_included_lazy_properties() {
    assert_eq!(
        Value::Object(default_included().to_array()),
        json!({ "name": "Ruben", "conditional": "shown", "default_included": "default" })
    );
    let excluded = default_included()
        .exclude(["default_included"])
        .include(["hidden_conditional"])
        .to_value();
    assert_eq!(excluded, json!({ "name": "Ruben", "conditional": "shown" }));
}

#[test]
fn only_and_except_work_on_all_properties() {
    let song = SongData {
        title: "Never Gonna Give You Up".to_owned(),
        artist: "Rick Astley".to_owned(),
    };
    assert_eq!(
        song.clone().only(["title"]).to_value(),
        json!({ "title": "Never Gonna Give You Up" })
    );
    assert_eq!(song.except(["title"]).to_value(), json!({ "artist": "Rick Astley" }));

    let calls = Arc::new(AtomicUsize::new(0));
    let value = album(calls).include(["songs.*"]).except(["songs.artist"]).to_value();
    assert_eq!(value["songs"][0], json!({ "title": "Never Gonna Give You Up" }));
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MappedData {
    pub first_name: String,
    #[serde(default)]
    pub nickname: Optional<String>,
}

impl Data for MappedData {
    fn with(&self) -> serde_json::Map<String, Value> {
        let mut map = serde_json::Map::new();
        map.insert("endpoint".to_owned(), json!(format!("/users/{}", self.first_name)));
        map
    }
}

#[test]
fn names_optional_and_additional_properties() {
    let data = MappedData::from_value(json!({ "firstName": "Freek" })).unwrap();
    assert!(data.nickname.is_missing());
    assert_eq!(
        Value::Object(data.to_array()),
        json!({ "firstName": "Freek", "endpoint": "/users/Freek" })
    );

    let with_nickname = MappedData {
        first_name: "Freek".to_owned(),
        nickname: Optional::Present("freekmurze".to_owned()),
    };
    let value = with_nickname.additional(json!({ "extra": true })).to_value();
    assert_eq!(
        value,
        json!({ "firstName": "Freek", "nickname": "freekmurze", "endpoint": "/users/Freek", "extra": true })
    );
}

#[test]
fn collections_transform_each_item() {
    let calls = Arc::new(AtomicUsize::new(0));
    let albums = vec![album(calls.clone()), album(calls)];
    let value = albums.include(["songs.title"]).to_value();
    assert_eq!(value[1]["songs"][1], json!({ "title": "Giving Up on Love" }));
}

fn app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(DataServiceProvider);
        })
        .with_config(|settings, _| settings.section_mut::<DataConfig>().wrap = Some("data".to_owned()))
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.get("/album", async |request: Request| {
                    album(Arc::new(AtomicUsize::new(0))).to_response(&request)
                });
                route.post("/album", async |request: Request| {
                    album(Arc::new(AtomicUsize::new(0))).to_response(&request)
                });
                route.get("/albums", async |request: Request| {
                    vec![album(Arc::new(AtomicUsize::new(0)))].to_response(&request)
                });
                route.get("/unwrapped", async || {
                    SongData {
                        title: "a".to_owned(),
                        artist: "b".to_owned(),
                    }
                    .transformation()
                    .without_wrapping()
                });
            });
        })
        .create()
}

#[laravel::test(app = app)]
async fn responses_wrap_and_read_request_partials(app: Application) {
    app.get("/api/album")
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "title": "Together Forever" } }));
    let included = app.get("/api/album?include=songs").await;
    included.assert_json(json!({ "data": { "title": "Together Forever", "songs": [{}, {}] } }));
    let not_allowed = app.get("/api/album?include=songs.title").await;
    not_allowed.assert_json(json!({ "data": { "title": "Together Forever" } }));
    app.post("/api/album").await.assert_status(201);
    app.get("/api/albums?include=songs")
        .await
        .assert_json(json!({ "data": [{ "title": "Together Forever", "songs": [{}, {}] }] }));
    app.get("/api/unwrapped")
        .await
        .assert_json(json!({ "title": "a", "artist": "b" }));
}
