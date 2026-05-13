#![no_main]

use auth_app::auth_core::run_fuzz_case;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    run_fuzz_case(data);
});
