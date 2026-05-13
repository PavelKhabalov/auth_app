use afl::fuzz;
use auth_app::auth_core::run_fuzz_case;

fn main() {
    fuzz!(|data: &[u8]| {
        run_fuzz_case(data);
    });
}
