use std::{
	fmt,
	sync::{Mutex as StdMutex, MutexGuard, TryLockError},
};

/// A mutual exclusion primitive useful for protecting shared data.
///
/// This is a [`StdMutex`] that does NOT implement poisoning.
pub struct Mutex<T: ?Sized>(pub(crate) StdMutex<T>);

impl<T> Mutex<T> {
	/// Creates a new mutex in an unlocked state ready for use.
	///
	/// *See [`StdMutex::new`]*
	pub const fn new(t: T) -> Mutex<T> {
		Self(StdMutex::new(t))
	}
}

impl<T: ?Sized> Mutex<T> {
	/// Acquires a mutex, blocking the current thread until it is able to do so.
	///
	/// *See [`StdMutex::lock`]*
	pub fn lock(&self) -> MutexGuard<'_, T> {
		match self.0.lock() {
			Ok(guard) => guard,
			Err(poisoned) => poisoned.into_inner(),
		}
	}

	/// Attempts to acquire this lock.
	///
	/// *See [`StdMutex::try_lock`]*
	pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
		match self.0.try_lock() {
			Ok(guard) => Some(guard),
			Err(err) => match err {
				TryLockError::Poisoned(poisoned) => Some(poisoned.into_inner()),
				TryLockError::WouldBlock => None,
			},
		}
	}

	/// Consumes this mutex, returning the underlying data.
	///
	/// *See [`StdMutex::into_inner`]*
	pub fn into_inner(self) -> T
	where
		T: Sized,
	{
		match self.0.into_inner() {
			Ok(inner) => inner,
			Err(poisoned) => poisoned.into_inner(),
		}
	}

	/// Returns a mutable reference to the underlying data.
	///
	/// *See [`StdMutex::get_mut`]*
	pub fn get_mut(&mut self) -> &mut T {
		match self.0.get_mut() {
			Ok(inner) => inner,
			Err(poisoned) => poisoned.into_inner(),
		}
	}
}

impl<T: Default> Default for Mutex<T> {
	fn default() -> Self {
		Self(StdMutex::default())
	}
}

impl<T> From<T> for Mutex<T> {
	fn from(value: T) -> Self {
		Self(StdMutex::from(value))
	}
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for Mutex<T> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		self.0.fmt(f)
	}
}

#[cfg(feature = "serde")]
impl<T: ?Sized + serde::Serialize> serde::Serialize for Mutex<T> {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer,
	{
		self.0.serialize(serializer)
	}
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Mutex<T> {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>,
	{
		Ok(Self(StdMutex::deserialize(deserializer)?))
	}
}
