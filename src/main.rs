use anki_bridge::prelude::*;

use std::{ fs, path::Path };
use toml;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
struct Config {
    decks: Vec<String>,
}

fn main() -> anyhow::Result<()>{
    // Creates a client to connect to the Anki instance running on the local computer
    let anki = AnkiClient::default();
    let profile = anki.request(GetActiveProfileRequest {});
    match profile {
        Ok(name) => {
            println!("Active profile: {name}");
        }
        Err(_) => {
            panic!(
                "No connected Anki client, please make sure it is running and AnkiConnect is installed"
            );
        }
    }

    //config fetching and parsing
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("config.toml");
    let config_str = fs::read_to_string(config_path).expect("Failed to read config");
    let config: Config = toml::from_str(&config_str).unwrap();
    //dbg!(&config);

    //uploading fonts
    let fonts_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts/");
    for entry in fs::read_dir(fonts_path)
    .expect("Failed to read directory") {
        let entry = entry.unwrap(); // each entry is a Result
        let path = entry.path();

        if path.is_file() {
            if let Some(name) = path.file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.insert(0, '_')) {
                dbg!(&name);
                anki.request(StoreMediaFileRequest {
                    filename: name,

                })
            }
        }
    }

    let mut notes_to_edit = Vec::<NoteId>::new();
    for deck in config.decks {
        let cards = anki
            .request(FindNotesRequest {
                query: format!("deck:{}", deck),
            })
            .unwrap();
        //dbg!(&cards);
        notes_to_edit.extend(cards.0);
    }
    dbg!(&notes_to_edit);

    let notesinfo = anki.request(NotesInfoRequest {
        notes: notes_to_edit,
    });
    //dbg!(&notesinfo);

    Ok(())
}


//todo:
//  rewrite parts with error handling to use anyhow
//  make it upload fonts
//  make it append font style at random