#![allow(dead_code)]

use crate::datamodel::{Ability, Action, AttackAction, BlockAction, Skill};

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamedSkill {
    Test_0_Attack4_0,
    Test_0_Block4_0,
    Test_1_Attack4_0,
    Test_1_Block4_0,
    Test_0_Block2_1,

    QuickStrike,
    QuickBlock,
    CalculatedStrike,
    CalculatedBlock,
    KillingBlow,
}

fn basic_attack(wind_up_time: u32, damage: u32, wind_down_time: u32) -> Skill {
    Skill {
        abilities: vec![Ability {
            wind_up_time,
            wind_down_time,
            action: Action::Attack(AttackAction { damage }),
        }],
    }
}
fn basic_block(wind_up_time: u32, block: u32, wind_down_time: u32) -> Skill {
    Skill {
        abilities: vec![Ability {
            wind_up_time,
            wind_down_time,
            action: Action::Block(BlockAction { block }),
        }],
    }
}

impl NamedSkill {
    pub fn definition(&self) -> Skill {
        match self {
            NamedSkill::Test_0_Attack4_0 => basic_attack(0, 4, 0),
            NamedSkill::Test_1_Attack4_0 => basic_attack(1, 4, 0),
            NamedSkill::Test_0_Block4_0 => basic_block(0, 4, 0),
            NamedSkill::Test_1_Block4_0 => basic_block(1, 4, 0),
            NamedSkill::Test_0_Block2_1 => basic_block(0, 2, 1),

            NamedSkill::QuickStrike => basic_attack(0, 4, 1),
            NamedSkill::QuickBlock => basic_block(0, 4, 1),
            NamedSkill::CalculatedStrike => basic_attack(1, 5, 0),
            NamedSkill::CalculatedBlock => basic_block(1, 5, 0),
            NamedSkill::KillingBlow => basic_attack(2, 10, 3),
        }
    }
}
