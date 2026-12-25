#![feature(proc_macro_hygiene)]

use smash::app::lua_bind::*;
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use smashline::*;

#[fighter_init]
fn koopag_init(fighter: &mut L2CFighterCommon) {
    unsafe {
        let fighter_kind = smash::app::utility::get_kind(&mut *fighter.module_accessor);
        if fighter_kind == *FIGHTER_KIND_KOOPAG {
            let color = WorkModule::get_int(
                fighter.module_accessor,
                *FIGHTER_INSTANCE_WORK_ID_INT_COLOR,
            );
            if color >= 8 {
                let wrapped_color = color % 8;
                WorkModule::set_int(
                    fighter.module_accessor,
                    wrapped_color,
                    *FIGHTER_INSTANCE_WORK_ID_INT_COLOR,
                );
            }
        }
    }
}

#[skyline::main(name = "koopag_slot_fix")]
pub fn main() {
    Agent::new("koopag")
        .on_init(koopag_init)
        .install();
}
