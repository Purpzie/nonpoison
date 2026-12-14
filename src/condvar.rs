use std::{
	fmt,
	sync::{Condvar as StdCondvar, MutexGuard, WaitTimeoutResult},
	time::Duration,
};

/// A Condition Variable.
///
/// This is a [`StdCondvar`] that works with [`nonpoison::Mutex`](crate::Mutex).
#[derive(Default)]
pub struct Condvar(StdCondvar);

impl Condvar {
	/// Creates a new condition variable which is ready to be waited on and notified.
	///
	/// *See [`StdCondvar::new`]*
	pub const fn new() -> Self {
		Self(StdCondvar::new())
	}

	/// Blocks the current thread until this condition variable receives a notification.
	///
	/// *See [`StdCondvar::wait`]*
	pub fn wait<'a, T>(&self, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
		match self.0.wait(guard) {
			Ok(guard) => guard,
			Err(poisoned) => poisoned.into_inner(),
		}
	}

	/// Blocks the current thread until the provided condition becomes false.
	///
	/// *See [`StdCondvar::wait_while`]*
	pub fn wait_while<'a, T, F>(&self, guard: MutexGuard<'a, T>, condition: F) -> MutexGuard<'a, T>
	where
		F: FnMut(&mut T) -> bool,
	{
		match self.0.wait_while(guard, condition) {
			Ok(guard) => guard,
			Err(poisoned) => poisoned.into_inner(),
		}
	}

	/// Waits on this condition variable for a notification, timing out after a specified duration.
	///
	/// *See [`StdCondvar::wait_timeout`]*
	pub fn wait_timeout<'a, T>(
		&self,
		guard: MutexGuard<'a, T>,
		dur: Duration,
	) -> (MutexGuard<'a, T>, WaitTimeoutResult) {
		match self.0.wait_timeout(guard, dur) {
			Ok(output) => output,
			Err(poisoned) => poisoned.into_inner(),
		}
	}

	/// Waits on this condition variable for a notification, timing out after a specified duration.
	///
	/// *See [`StdCondvar::wait_timeout_while`]*
	pub fn wait_timeout_while<'a, T, F>(
		&self,
		guard: MutexGuard<'a, T>,
		dur: Duration,
		condition: F,
	) -> (MutexGuard<'a, T>, WaitTimeoutResult)
	where
		F: FnMut(&mut T) -> bool,
	{
		match self.0.wait_timeout_while(guard, dur, condition) {
			Ok(output) => output,
			Err(poisoned) => poisoned.into_inner(),
		}
	}

	/// Wakes up one blocked thread on this condvar.
	///
	/// *See [`StdCondvar::notify_one`]*
	pub fn notify_one(&self) {
		self.0.notify_one();
	}

	/// Wakes up all blocked threads on this condvar.
	///
	/// *See [`StdCondvar::notify_all`]*
	pub fn notify_all(&self) {
		self.0.notify_all();
	}
}

impl fmt::Debug for Condvar {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		self.0.fmt(f)
	}
}
