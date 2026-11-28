use core::fmt;

use crate::{
    datamodel::{Action, AttackAction, BlockAction, Intent, IntentType},
    named_ability::NamedSkill,
};

impl fmt::Display for NamedSkill {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:<32}", format!("{:?}", self))?;
        for ability in self.definition().abilities {
            if ability.wind_up_time > 0 {
                write!(f, "{}⏳\t", ability.wind_up_time)?;
            }
            match ability.action {
                Action::Attack(AttackAction { damage }) => write!(f, "{}⚔️\t", damage)?,
                Action::Block(BlockAction { block }) => write!(f, "{}🛡️\t", block)?,
            }
            if ability.wind_down_time > 0 {
                write!(f, "{}⏳\t", ability.wind_down_time)?;
            }
        }
        Ok(())
    }
}

impl fmt::Display for Intent {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.remaining_wind_up_time > 0 {
            write!(f, "{}⏳\t", self.remaining_wind_up_time)?;
        }
        match self.intent_type {
            IntentType::Attack => write!(f, "⚔️"),
            IntentType::Block => write!(f, "🛡️"),
        }
    }
}
