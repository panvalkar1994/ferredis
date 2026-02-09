use std::collections::HashMap;

use super::Command;
use crate::redis_commands;

pub fn build_command_table() -> HashMap<&'static str, Command> {
    redis_commands! {
        PING {
            arity: -1,
            flags: [],
            handler: handle_ping,
        }
        AUTH {
            arity: 2,
            flags: [],
            handler: handle_auth,
        }
        TIME {
            arity: 1,
            flags: [],
            handler: handle_time,
        }
        SET {
            arity: -3,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_set,
        }
        GET {
            arity: 2,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_get,
        }
        DEL {
            arity: -2,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_delete,
        }
        EXISTS {
            arity: -2,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_exists,
        }
        INCR {
            arity: 2,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_incr,
        }
        DECR {
            arity: 2,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_decr,
        }
        INCRBY {
            arity: 3,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_incrby,
        }
        DECRBY {
            arity: 3,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_decrby,
        }
        TTL {
            arity: 2,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_ttl,
        }
        EXPIRE {
            arity: 3,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_expire,
        }
        PERSIST {
            arity: 2,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_persist,
        }
        PTTL {
            arity: 2,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_pttl,
        }
        PEXPIRE {
            arity: 3,
            flags: [NEEDS_DB, NEEDS_AUTH],
            handler: handle_pexpire,
        }
    }
}
