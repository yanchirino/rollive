#![allow(unsafe_code, reason = "FFI to the system thread schedulers")]

/// Puts the calling thread in the highest interactive service class, so a busy or hidden app
/// keeps its frame cadence.
pub fn raise_thread_priority() {
    #[cfg(target_os = "macos")]
    // SAFETY: only changes the scheduling class of the calling thread.
    unsafe {
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0);
    }
}

/// Like [`raise_thread_priority`], and also registers the thread with the system's pro audio
/// scheduler where there is one.
pub fn raise_audio_thread_priority() {
    raise_thread_priority();
    #[cfg(windows)]
    {
        let mut task_index = 0_u32;
        // SAFETY: the task name is a static wide string and the index outlives the call.
        let _ = unsafe {
            windows::Win32::System::Threading::AvSetMmThreadCharacteristicsW(
                windows::core::w!("Pro Audio"),
                &raw mut task_index,
            )
        };
    }
}
