//! First-boot setup: what `derisk setup` asks before anyone can log in, and
//! the commands that save the answers. The steps and their rules are in
//! `derisk-setup`, so they can be tested headless and drawn by either
//! toolkit.

pub use derisk_install::account::{
    ASK_CANCEL, ASK_PASSWORD_DIR, DEVICE_GROUPS, ask_socket, device_groups, has_regular_users,
    sentence, task_failure, user_name_for, user_name_problem,
};
pub use derisk_setup::{Account, Choices, Step, Task, plan};
