mod auth;
mod keys;
mod numeric;
mod ping;
mod server;
mod string;
mod table;

use crate::{client::Client, config::Config, db::DB, resp::RESPValue};

bitflags::bitflags! {
    pub struct CommandFlags: u32 {
        const NEEDS_DB   = 0b0001;
        const NEEDS_AUTH = 0b0010;
        const ADMIN      = 0b0100;
    }
}

pub struct CommandCtx<'c> {
    pub config: &'c Config,
    pub client: &'c mut Client,
    pub args: Vec<RESPValue>,
    pub db: &'c mut DB,
}

pub type CommandFn = fn(&mut CommandCtx) -> RESPValue;

pub struct Command {
    pub name: &'static str,
    pub arity: i32,
    pub flags: CommandFlags,
    pub handler: CommandFn,
}

#[macro_export]
macro_rules! redis_commands {
    (
        $(
            $name:ident {
                arity: $arity:expr,
                flags: [$($flag:ident),* $(,)?],
                handler: $handler:ident $(,)?
            }
        )*
    ) => {{
        let mut map = std::collections::HashMap::new();

        $(
            map.insert(
                stringify!($name),
                $crate::command::Command {
                    name: stringify!($name),
                    arity: $arity,
                    flags: $crate::command::CommandFlags::empty() $(| $crate::command::CommandFlags::$flag)*,
                    handler: $crate::command::$handler,
                }
            );
        )*

        map
    }};
}

pub use auth::handle_auth;
pub use keys::{
    handle_delete, handle_exists, handle_expire, handle_persist, handle_pexpire, handle_pttl,
    handle_ttl,
};
pub use numeric::{handle_decr, handle_decrby, handle_incr, handle_incrby};
pub use ping::handle_ping;
pub use server::handle_time;
pub use string::{handle_get, handle_set};
pub use table::build_command_table;
