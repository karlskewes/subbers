use crate::player::{Player, PlayerId};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// `Period` represents time sections of a `Game`. In football/soccer 'half' might be
/// the official term but here we use `Period` for all.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Period {
    pub start_time: Timestamp,
    pub end_time: Option<Timestamp>,
}

/// `Data` represents the unique data per game.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Data {
    pub periods: Vec<Period>,
    pub players: Vec<Player>,
    pub mvp: Option<PlayerId>, // player_id
}

impl Period {
    pub const fn new(start_time: Timestamp) -> Self {
        Self {
            start_time,
            end_time: None,
        }
    }

    pub const fn finish(&mut self, end_time: Timestamp) {
        self.end_time = Some(end_time);
    }
}

impl Default for Period {
    fn default() -> Self {
        Self {
            start_time: Timestamp::now(),
            end_time: None,
        }
    }
}
