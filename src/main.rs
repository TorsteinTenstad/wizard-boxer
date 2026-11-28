use crate::{
    datamodel::{CharacterType, MatchState},
    named_ability::NamedSkill,
    step_match_state::{intent, select_active_skill, step_match_state},
};
mod datamodel;
mod event;
mod named_ability;
mod step_match_state;
mod terminal_formatting;

fn main() {
    let mut match_state = MatchState::new(8, 8);

    let opponent_skills = [
        NamedSkill::QuickStrike,
        NamedSkill::QuickBlock,
        NamedSkill::CalculatedStrike,
        NamedSkill::CalculatedBlock,
        NamedSkill::KillingBlow,
    ];
    let player_skills = [
        NamedSkill::QuickStrike,
        NamedSkill::QuickBlock,
        NamedSkill::CalculatedStrike,
        NamedSkill::CalculatedBlock,
        NamedSkill::KillingBlow,
    ];

    loop {
        if match_state.opponent.active_skill.is_none() {
            let opponent_skill = opponent_skills
                .get((match_state.time / 2) as usize % opponent_skills.len())
                .unwrap()
                .clone();
            select_active_skill(&mut match_state, CharacterType::Opponent, opponent_skill);
        }
        if match_state.player.active_skill.is_none() {
            println!(
                "🧙 {}🩸 {}🛡️\t\t{}🛡️  {}🩸 🧌\t{}",
                match_state.player.health,
                match_state.player.block,
                match_state.opponent.block,
                match_state.opponent.health,
                intent(match_state.time, &match_state.opponent).unwrap(),
            );
            let chosen = inquire::Select::new("Select a skill to use", player_skills.to_vec())
                .without_help_message()
                .prompt()
                .unwrap();
            select_active_skill(&mut match_state, CharacterType::Player, chosen);
        }

        step_match_state(&mut match_state);

        for event in &match_state.events {
            println!("{}: {}", match_state.time, event);
        }
        if match_state.events.is_empty() {
            println!("{}: -", match_state.time);
        }
        match_state.events.clear();
        match (
            match_state.player.health == 0,
            match_state.opponent.health == 0,
        ) {
            (true, true) => {
                println!("Match tied!");
                break;
            }
            (_, true) => {
                println!("You won!");
                break;
            }
            (true, _) => {
                println!("You lost!");
                break;
            }
            _ => (),
        }
    }
}
