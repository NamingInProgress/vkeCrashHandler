use jni::EnvUnowned;
use jni::objects::JString;
use jni::sys::{jint, jobject, jstring};
use std::num::NonZeroI32;

#[cfg(target_os = "windows")]
pub mod win;
#[cfg(target_os = "linux")]
pub mod lin;

#[cfg(target_os = "windows")]
const LS: &str = "\r\n";

#[cfg(target_os = "linux")]
const LS: &str = "\n";

pub fn open(message: Option<&str>, code: Option<NonZeroI32>) {
    let mut txt = String::from("There was an unrecoverable error");
    if let Some(code) = code {
        txt.push_str(" with error code ");
        txt.push_str(&code.to_string());
    }
    if let Some(msg) = message {
        txt.push_str(LS);
        txt.push_str(LS);
        txt.push_str(msg);
    }

    #[cfg(target_os = "windows")]
    win::open(&txt);
    #[cfg(target_os = "linux")]
    lin::open(&txt);
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "system" fn Java_com_vke_core_CrashHandler_openDialog(mut env: EnvUnowned, _: jobject, msg: jstring, code: jint) {
    let _ = env.with_env_no_catch::<_, _, jni::errors::Error>(move |e| unsafe {
        let msg = JString::from_raw(e, msg);
        let msg = if msg.is_null() {
            None
        } else {
            Some(msg.to_string())
        };
        let code = NonZeroI32::new(code);
        open(msg.as_deref(), code);
        Ok(())
    });
}