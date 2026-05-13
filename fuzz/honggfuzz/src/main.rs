use auth_app::auth_core::run_fuzz_case;

fn main() {
    loop {
        honggfuzz::fuzz!(|data: &[u8]| {
            run_fuzz_case(data);
        });
    }
}
