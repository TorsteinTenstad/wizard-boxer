#![allow(dead_code)]

use crate::{
    datamodel::{
        Action, ActiveCharacterSkill, AttackAction, BlockAction, CharacterState, CharacterType,
        Intent, IntentType, MatchState,
    },
    event::{AttackEvent, BlockEvent, DamageEvent, Event, EventType},
    named_ability::NamedSkill,
};

pub fn step_match_state(match_state: &mut MatchState) {
    let (opponent_action, opponent_done) =
        action_to_execute(match_state.time, &match_state.opponent);
    let (player_action, player_done) = action_to_execute(match_state.time, &match_state.player);

    let player_first = matches!((&opponent_action, &player_action), (Some(o), Some(p)) if o.initiative() > p.initiative() );

    let actions_in_order = if player_first {
        [
            (player_action, CharacterType::Player),
            (opponent_action, CharacterType::Opponent),
        ]
    } else {
        [
            (opponent_action, CharacterType::Opponent),
            (player_action, CharacterType::Player),
        ]
    };

    for (action, source) in actions_in_order {
        if let Some(action) = action {
            match source {
                CharacterType::Opponent => execute_action(
                    &action,
                    &mut match_state.opponent,
                    &mut match_state.player,
                    CharacterType::Opponent,
                    CharacterType::Player,
                    &mut match_state.events,
                ),
                CharacterType::Player => execute_action(
                    &action,
                    &mut match_state.player,
                    &mut match_state.opponent,
                    CharacterType::Player,
                    CharacterType::Opponent,
                    &mut match_state.events,
                ),
            }
        }
    }
    if opponent_done {
        match_state.opponent.active_skill = None;
    }
    if player_done {
        match_state.player.active_skill = None;
    }
    match_state.time += 1;
}

fn action_to_execute(time: u32, character: &CharacterState) -> (Option<Action>, bool) {
    if character.health == 0 {
        return (None, true);
    }
    let Some(active_skill) = character.active_skill.as_ref() else {
        return (None, false);
    };
    let mut t = active_skill.started;
    for ability in active_skill.skill.definition().abilities {
        t += ability.wind_up_time;
        if t == time {
            return (Some(ability.action.clone()), ability.wind_down_time == 0);
        }
        if time < t {
            return (None, false);
        }
        t += ability.wind_down_time;
    }
    (None, true)
}

pub fn intent(time: u32, character: &CharacterState) -> Option<Intent> {
    let active_skill = character.active_skill.as_ref()?;
    let mut t = active_skill.started;
    for ability in active_skill.skill.definition().abilities {
        t += ability.wind_up_time;
        if time <= t {
            let intent_type = match ability.action {
                Action::Attack(_) => IntentType::Attack,
                Action::Block(_) => IntentType::Block,
            };
            return Some(Intent {
                remaining_wind_up_time: t - time,
                intent_type,
            });
        }
        t += ability.wind_down_time;
    }
    None
}

fn execute_action(
    action: &Action,
    source: &mut CharacterState,
    target: &mut CharacterState,
    source_type: CharacterType,
    target_type: CharacterType,
    events: &mut Vec<Event>,
) {
    match action {
        Action::Attack(AttackAction { damage }) => {
            events.push(Event {
                character: source_type,
                event_type: EventType::Attack(AttackEvent { damage: *damage }),
            });
            let blocked = u32::min(target.block, *damage);
            let unblocked = u32::min(target.health, damage - blocked);
            target.block -= blocked;
            target.health -= unblocked;
            let stunned_out_of_non_wind_down = if unblocked > 0 {
                target.active_skill = None;
                true
            } else {
                false
            };
            events.push(Event {
                character: target_type,
                event_type: EventType::Damage(DamageEvent {
                    blocked,
                    unblocked,
                    stunned_out_of_non_wind_down,
                }),
            });
            if target.health == 0 {
                events.push(Event {
                    character: target_type,
                    event_type: EventType::Death,
                });
            }
        }
        Action::Block(BlockAction { block }) => {
            events.push(Event {
                character: source_type,
                event_type: EventType::Block(BlockEvent { block: *block }),
            });
            source.block += block;
        }
    }
}

fn character(match_state: &mut MatchState, character_type: CharacterType) -> &mut CharacterState {
    match character_type {
        CharacterType::Player => &mut match_state.player,
        CharacterType::Opponent => &mut match_state.opponent,
    }
}

pub fn select_active_skill(
    match_state: &mut MatchState,
    character_type: CharacterType,
    skill: NamedSkill,
) {
    let started = match_state.time;
    let c = character(match_state, character_type);
    debug_assert_eq!(c.active_skill, None);
    c.active_skill = Some(ActiveCharacterSkill { started, skill });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        datamodel::{CharacterType, MatchState},
        event::{AttackEvent, DamageEvent, Event, EventType},
        named_ability::NamedSkill,
    };

    #[test]
    fn attacking_opponent_with_block_decreases_opponents_block() {
        let mut match_state = MatchState::new(1, 1);
        match_state.opponent.block = 10;

        select_active_skill(
            &mut match_state,
            CharacterType::Player,
            NamedSkill::Test_0_Attack4_0,
        );

        step_match_state(&mut match_state);
        assert_eq!(match_state.opponent.block, 6);
        assert_eq!(match_state.opponent.health, 1);
        assert_eq!(match_state.player.active_skill, None);
    }

    #[test]
    fn attacking_opponent_with_insufficient_block_decreases_opponents_life_and_stuns_opponent_in_wind_up() {
        let mut match_state = MatchState::new(10, 10);
        match_state.opponent.block = 2;

        select_active_skill(
            &mut match_state,
            CharacterType::Player,
            NamedSkill::Test_0_Attack4_0,
        );
        select_active_skill(
            &mut match_state,
            CharacterType::Opponent,
            NamedSkill::Test_1_Block4_0,
        );

        step_match_state(&mut match_state);
        assert_eq!(match_state.opponent.health, 8);
        assert_eq!(match_state.opponent.active_skill, None);
    }

    #[test]
    fn attacking_opponent_with_insufficient_block_does_not_stun_opponent_in_wind_down() {
        let mut match_state = MatchState::new(10, 10);

        select_active_skill(
            &mut match_state,
            CharacterType::Player,
            NamedSkill::Test_0_Attack4_0,
        );
        select_active_skill(
            &mut match_state,
            CharacterType::Opponent,
            NamedSkill::Test_0_Block2_1,
        );

        step_match_state(&mut match_state);
        assert_eq!(match_state.opponent.health, 8);
        assert_ne!(match_state.opponent.active_skill, None);
    }

    #[test]
    fn attacking_at_the_same_time_allows_both_attacks_to_finish_without_interruptions_by_stuns() {
        let mut match_state = MatchState::new(10, 10);

        select_active_skill(
            &mut match_state,
            CharacterType::Player,
            NamedSkill::Test_0_Attack4_0,
        );
        select_active_skill(
            &mut match_state,
            CharacterType::Opponent,
            NamedSkill::Test_0_Attack4_0,
        );

        step_match_state(&mut match_state);
        assert_eq!(match_state.player.health, 6);
        assert_eq!(match_state.opponent.health, 6);
    }

    #[test]
    fn attacking_and_blocking_at_the_same_time_allows_resolves_in_initiative_order() {
        let mut match_state = MatchState::new(10, 10);

        select_active_skill(
            &mut match_state,
            CharacterType::Player,
            NamedSkill::Test_0_Attack4_0,
        );
        select_active_skill(
            &mut match_state,
            CharacterType::Opponent,
            NamedSkill::Test_0_Block4_0,
        );

        step_match_state(&mut match_state);
        assert_eq!(match_state.player.health, 10);
        assert_eq!(match_state.opponent.health, 10);
        assert_eq!(match_state.player.block, 0);
        assert_eq!(match_state.opponent.block, 0);

        select_active_skill(
            &mut match_state,
            CharacterType::Player,
            NamedSkill::Test_0_Block4_0,
        );
        select_active_skill(
            &mut match_state,
            CharacterType::Opponent,
            NamedSkill::Test_0_Attack4_0,
        );

        step_match_state(&mut match_state);
        assert_eq!(match_state.player.health, 10);
        assert_eq!(match_state.opponent.health, 10);
        assert_eq!(match_state.player.block, 0);
        assert_eq!(match_state.opponent.block, 0);
    }

    #[test]
    fn skills_with_nonzero_wind_up_are_delayed_by_wind_up() {
        let mut match_state = MatchState::new(1, 1);

        select_active_skill(
            &mut match_state,
            CharacterType::Player,
            NamedSkill::Test_1_Block4_0,
        );

        assert_eq!(match_state.player.block, 0);
        step_match_state(&mut match_state);
        assert_eq!(match_state.player.block, 0);
        step_match_state(&mut match_state);
        assert_ne!(match_state.player.block, 0);
    }

    #[test]
    fn blocking_skill_increases_block_and_generates_block_event() {
        let mut match_state = MatchState::new(1, 1);

        select_active_skill(
            &mut match_state,
            CharacterType::Player,
            NamedSkill::Test_0_Block4_0,
        );

        assert_eq!(match_state.player.block, 0);
        step_match_state(&mut match_state);
        assert_eq!(match_state.player.block, 4);
        assert_eq!(
            match_state.events.first(),
            Some(&Event {
                event_type: EventType::Block(BlockEvent { block: 4 }),
                character: CharacterType::Player
            })
        );
    }

    #[test]
    fn partially_blocked_killing_blow_generates_attack_damage_and_death_events() {
        let mut match_state = MatchState::new(2, 2);
        match_state.opponent.block = 2;

        select_active_skill(
            &mut match_state,
            CharacterType::Player,
            NamedSkill::Test_0_Attack4_0,
        );

        step_match_state(&mut match_state);

        assert_eq!(
            match_state.events.first(),
            Some(&Event {
                event_type: EventType::Attack(AttackEvent { damage: 4 }),
                character: CharacterType::Player
            })
        );
        assert_eq!(
            match_state.events.get(1),
            Some(&Event {
                event_type: EventType::Damage(DamageEvent {
                    blocked: 2,
                    unblocked: 2,
                    stunned_out_of_non_wind_down: true,
                }),
                character: CharacterType::Opponent
            })
        );
        assert_eq!(match_state.opponent.health, 0);
        assert_eq!(
            match_state.events.get(2),
            Some(&Event {
                event_type: EventType::Death,
                character: CharacterType::Opponent
            })
        );
    }
}
