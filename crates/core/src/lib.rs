//! Platform-neutral logic of paseo-companion. No I/O here: everything is a pure function of its inputs, so it is
//! tested without a desktop. The app feeds the daemon's messages and the clock in and draws what comes out.

pub mod companion;
pub mod config;
pub mod i18n;
pub mod paseo;
