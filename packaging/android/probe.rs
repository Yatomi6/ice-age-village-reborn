//! Independent JNI smoke test. No client data or native window required.
#[no_mangle]
pub extern "system" fn Java_org_reborn_diagnostic_Probe_bits(_: *mut (), _: *mut ()) -> i32 {
    usize::BITS as i32
}
