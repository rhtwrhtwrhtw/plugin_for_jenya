use anki_bridge::prelude::*;

use std::{ fs, path::Path };
use toml::*;

fn main() {
    // Creates a client to connect to the Anki instance running on the local computer
    let anki = AnkiClient::default();

    //config fetching and parsing
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("config.toml");
    let config_vec: Vec<u8> = fs::read(config_path).expect("Failed to read config");
    let config = String::from_utf8(config_vec)
        .expect("Config is not UTF-8")
        .parse::<Table>()
        .unwrap();
    dbg!(&config);

    let decks = config.get("decks").and_then(|d| d.as_array());
    let mut cards_to_edit = Vec::<i64>::new();

    for deck.unwrap().to_string() in decks {
        let cards: Vec<i64> = anki
        .request(FindCardsRequest {
            query: format!("deck:{}", deck)
        })
        .unwrap();
        cards_to_edit.extend(cards);
    }
    
        dbg!(&cards_to_edit);
}
