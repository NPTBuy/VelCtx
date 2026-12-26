#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use velctx_lib::single_instance::{
    show_already_running_dialog, SingleInstanceError, SingleInstanceGuard,
};

fn main() {
    let _guard = match SingleInstanceGuard::acquire() {
        Ok(guard) => guard,
        Err(SingleInstanceError::AlreadyRunning) => {
            show_already_running_dialog();
            return;
        }
        Err(_) => {
            // Do not block startup if Windows mutex creation fails unexpectedly.
            velctx_lib::run();
            return;
        }
    };

    velctx_lib::run();
}
