use std::path::PathBuf;

pub fn database_path() -> PathBuf {
    bevy::android::ANDROID_APP
        .get()
        .expect("Android activity must be initialized before opening the profile")
        .internal_data_path()
        .expect("Android private files directory is unavailable")
        .join("negrous_perunous.db")
}
