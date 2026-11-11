//! Provides Android functionality for Bevy Engine.

#![cfg(target_os = "android")]

use std::sync::{Mutex, PoisonError};

pub use android_activity;
use android_activity::AndroidApp;

/// Stores the [`AndroidApp`] for the current Android activity.
pub static ANDROID_APP: AndroidAppStorage = AndroidAppStorage {
    app: Mutex::new(None),
};

/// Holds an Android app handle that can be replaced when the activity is recreated.
pub struct AndroidAppStorage {
    app: Mutex<Option<AndroidApp>>,
}

impl AndroidAppStorage {
    /// Returns a clone of the current handle, if one has been registered.
    pub fn get(&self) -> Option<AndroidApp> {
        self.app
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Registers the handle for the newly created activity.
    pub fn set(&self, app: AndroidApp) {
        let previous_app = self
            .app
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(app);
        drop(previous_app);
    }
}
