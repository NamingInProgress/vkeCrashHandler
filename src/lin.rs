use rfd::{MessageButtons, MessageDialog, MessageLevel};

pub fn open(message: &str) {
    MessageDialog::new()
        .set_buttons(MessageButtons::Ok)
        .set_title("Fatal vke error")
        .set_level(MessageLevel::Error)
        .set_description(message)
        .show();
}