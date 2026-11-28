#![allow(dead_code)]

use core::fmt;

use crate::datamodel::CharacterType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub character: CharacterType,
    pub event_type: EventType,
}
fn emoji(character_type: CharacterType) -> &'static str {
    match character_type {
        CharacterType::Player => "🧙",
        CharacterType::Opponent => "🧌",
    }
}
impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.event_type {
            EventType::Attack(AttackEvent { damage }) => {
                write!(
                    f,
                    "{:?} attacked for {} damage",
                    emoji(self.character),
                    damage
                )
            }
            EventType::Damage(DamageEvent {
                blocked,
                unblocked,
                stunned_out_of_non_wind_down,
            }) => write!(
                f,
                "{:?} blocked {} damage and lost {} life{}",
                emoji(self.character),
                blocked,
                unblocked,
                if stunned_out_of_non_wind_down {
                    ", stunning them out of their active skill"
                } else {
                    ""
                }
            ),
            EventType::Block(BlockEvent { block }) => {
                write!(f, "{:?} gained {} block", emoji(self.character), block)
            }
            EventType::Death => write!(f, "{:?} died", emoji(self.character)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventType {
    Attack(AttackEvent),
    Damage(DamageEvent),
    Block(BlockEvent),
    Death,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AttackEvent {
    pub damage: u32,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DamageEvent {
    pub blocked: u32,
    pub unblocked: u32,
    pub stunned_out_of_non_wind_down: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BlockEvent {
    pub block: u32,
}
