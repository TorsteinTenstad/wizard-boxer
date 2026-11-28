#![allow(dead_code)]

use crate::{event::Event, named_ability::NamedSkill};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MatchState {
    pub time: u32,
    pub player: CharacterState,
    pub opponent: CharacterState,
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterType {
    Player,
    Opponent,
}

impl MatchState {
    pub fn new(player_health: u32, opponent_health: u32) -> Self {
        Self {
            player: CharacterState {
                health: player_health,
                ..Default::default()
            },
            opponent: CharacterState {
                health: opponent_health,
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CharacterState {
    pub health: u32,
    pub block: u32,
    pub active_skill: Option<ActiveCharacterSkill>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AttackAction {
    pub damage: u32,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BlockAction {
    pub block: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Block(BlockAction),
    Attack(AttackAction),
}

impl Action {
    pub fn initiative(&self) -> u32 {
        match self {
            Action::Block(_) => 0,
            Action::Attack(_) => 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntentType {
    Attack,
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intent {
    pub remaining_wind_up_time: u32,
    pub intent_type: IntentType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ability {
    pub wind_up_time: u32,
    pub wind_down_time: u32,
    pub action: Action,
}
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Skill {
    pub abilities: Vec<Ability>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveCharacterSkill {
    pub started: u32,
    pub skill: NamedSkill,
}
