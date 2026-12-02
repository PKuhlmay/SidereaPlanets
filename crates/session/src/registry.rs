//! The sessions of an app with several windows: one [`Session`] per window, found by the label of the window, all calculating in
//! one thread pool. Closing a window drops its session and with it the recording and every result held in memory.

use crate::{SessionError, compute::ComputeState, compute::logical_cores, session::Session};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

/// The sessions by window label, and the pool they share (the *CPUs* field is one setting for all of them).
pub struct Sessions {
    compute: Arc<ComputeState>,
    by_key: Mutex<HashMap<String, Arc<Session>>>,
}

impl Sessions {
    /// No session yet; the shared pool uses all logical cores.
    pub fn new() -> Result<Self, SessionError> {
        Ok(Self {
            compute: Arc::new(ComputeState::with_threads(logical_cores())?),
            by_key: Mutex::default(),
        })
    }

    /// The session of the window `key`; a window that has none yet gets an empty one.
    pub fn get_or_create(&self, key: &str) -> Arc<Session> {
        self.map()
            .entry(key.to_owned())
            .or_insert_with(|| Arc::new(Session::with_compute(self.compute.clone())))
            .clone()
    }

    /// The session of the window `key`, if it has one.
    pub fn get(&self, key: &str) -> Option<Arc<Session>> {
        self.map().get(key).cloned()
    }

    /// The window `key` is gone: its session stops what it runs and is dropped. A calculation that still holds the session
    /// ends at its next step and frees the memory then. Returns whether there was a session.
    pub fn remove(&self, key: &str) -> bool {
        let removed = self.map().remove(key);
        if let Some(session) = &removed {
            session.cancel_all();
        }
        removed.is_some()
    }

    /// The labels of the windows that have a session, in no particular order.
    pub fn keys(&self) -> Vec<String> {
        self.map().keys().cloned().collect()
    }

    /// *CPUs*: from now on the calculations of all sessions use this many threads. Returns the number in use, which differs from
    /// `count` when that was outside 1 to the number of logical cores.
    pub fn set_cpus(&self, count: u32) -> Result<usize, SessionError> {
        self.compute.set_threads(count)
    }

    /// The number of threads the calculations use now.
    pub fn cpus(&self) -> usize {
        self.compute.threads()
    }

    fn map(&self) -> std::sync::MutexGuard<'_, HashMap<String, Arc<Session>>> {
        self.by_key.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_gets_its_session_once_and_finds_it_again() {
        let sessions = Sessions::new().unwrap();
        assert!(sessions.get("main").is_none());
        let first = sessions.get_or_create("main");
        assert!(Arc::ptr_eq(&first, &sessions.get_or_create("main")));
        assert!(Arc::ptr_eq(&first, &sessions.get("main").unwrap()));
    }

    #[test]
    fn two_windows_have_two_sessions() {
        let sessions = Sessions::new().unwrap();
        let one = sessions.get_or_create("main");
        let two = sessions.get_or_create("work-2");
        assert!(!Arc::ptr_eq(&one, &two));
        let mut keys = sessions.keys();
        keys.sort();
        assert_eq!(keys, ["main", "work-2"]);
    }

    #[test]
    fn closing_a_window_drops_its_session_and_leaves_the_others() {
        let sessions = Sessions::new().unwrap();
        let kept = sessions.get_or_create("main");
        let dropped = Arc::downgrade(&sessions.get_or_create("work-2"));
        assert!(sessions.remove("work-2"));
        assert!(sessions.get("work-2").is_none());
        assert!(
            dropped.upgrade().is_none(),
            "the session is still in memory"
        );
        assert!(Arc::ptr_eq(&kept, &sessions.get("main").unwrap()));
        assert!(!sessions.remove("work-2"));
    }

    #[test]
    fn a_session_in_use_by_a_calculation_ends_when_that_lets_go() {
        let sessions = Sessions::new().unwrap();
        let running = sessions.get_or_create("work-2");
        let weak = Arc::downgrade(&running);
        sessions.remove("work-2");
        // The calculation still holds it; the registry no longer does.
        assert!(weak.upgrade().is_some());
        drop(running);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn a_window_that_closes_cancels_what_runs_in_it() {
        use crate::progress::Operation;
        let sessions = Sessions::new().unwrap();
        let session = sessions.get_or_create("work-2");
        sessions.remove("work-2");
        for operation in [Operation::Align, Operation::Stack, Operation::Wavelet] {
            assert_eq!(
                session.job_control(operation).control(),
                planets_core::align::Control::Cancel
            );
        }
    }

    #[test]
    fn the_sessions_share_one_pool_and_a_window_does_not_start_its_own() {
        let sessions = Sessions::new().unwrap();
        let one = sessions.get_or_create("main");
        let two = sessions.get_or_create("work-2");
        assert_eq!(sessions.set_cpus(1), Ok(1));
        assert_eq!(one.cpus(), 1);
        assert_eq!(two.cpus(), 1);
        // A change made through one session reaches the other and the registry.
        assert_eq!(two.set_cpus(u32::MAX), Ok(logical_cores()));
        assert_eq!(one.cpus(), logical_cores());
        assert_eq!(sessions.cpus(), logical_cores());
    }

    #[test]
    fn a_calculation_of_one_session_runs_in_the_shared_pool() {
        let sessions = Sessions::new().unwrap();
        sessions.set_cpus(1).unwrap();
        let one = sessions.get_or_create("main");
        let two = sessions.get_or_create("work-2");
        assert_eq!(one.compute.install(rayon::current_num_threads), 1);
        assert_eq!(two.compute.install(rayon::current_num_threads), 1);
    }

    #[test]
    fn cancelling_in_one_session_does_not_touch_another() {
        use crate::progress::Operation;
        let sessions = Sessions::new().unwrap();
        let one = sessions.get_or_create("main");
        let two = sessions.get_or_create("work-2");
        one.cancel(Operation::Align);
        assert_eq!(
            one.job_control(Operation::Align).control(),
            planets_core::align::Control::Cancel
        );
        assert_eq!(
            two.job_control(Operation::Align).control(),
            planets_core::align::Control::Continue
        );
    }

    #[test]
    fn a_new_session_has_no_recording() {
        let sessions = Sessions::new().unwrap();
        assert!(!sessions.get_or_create("main").has_recording());
    }
}
