//! The rules and a character in words and numbers, for the screen and the play sheet alike.
//! Nothing here knows the user interface: each module names what it uses.

mod attributes;
mod bonuses;
mod contacts;
mod creation;
mod drake;
mod drugs;
mod gear;
mod lifestyles;
mod magic;
mod matrix;
mod messages;
mod money;
mod resonance;
mod skills;
mod vehicles;
mod weapons;

pub(crate) use attributes::*;
pub(crate) use bonuses::*;
pub(crate) use contacts::*;
pub(crate) use creation::*;
pub(crate) use drake::*;
pub(crate) use drugs::*;
pub(crate) use gear::*;
pub(crate) use lifestyles::*;
pub(crate) use magic::*;
pub(crate) use matrix::*;
pub(crate) use messages::*;
pub(crate) use money::*;
pub(crate) use resonance::*;
pub(crate) use skills::*;
pub(crate) use vehicles::*;
pub(crate) use weapons::*;
