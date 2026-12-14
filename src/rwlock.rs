use std::{
	fmt,
	sync::{RwLock as StdRwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError},
};

/// A reader-writer lock.
///
/// This is a [`StdRwLock`] that does NOT implement poisoning.
pub struct RwLock<T: ?Sized>(StdRwLock<T>);

impl<T> RwLock<T> {
	/// Creates a new instance of an `RwLock<T>` which is unlocked.
	///
	/// *See [`StdRwLock::new`]*
	pub const fn new(t: T) -> Self {
		Self(StdRwLock::new(t))
	}
}

impl<T: ?Sized> RwLock<T> {
	/// Locks this `RwLock` with shared read access, blocking the current thread until it can be
	/// acquired.
	///
	/// *See [`StdRwLock::read`]*
	pub fn read(&self) -> RwLockReadGuard<'_, T> {
		match self.0.read() {
			Ok(guard) => guard,
			Err(poisoned) => poisoned.into_inner(),
		}
	}

	/// Attempts to acquire this `RwLock` with shared read access.
	///
	/// *See [`StdRwLock::try_read`]*
	pub fn try_read(&self) -> Option<RwLockReadGuard<'_, T>> {
		match self.0.try_read() {
			Ok(guard) => Some(guard),
			Err(err) => match err {
				TryLockError::Poisoned(poisoned) => Some(poisoned.into_inner()),
				TryLockError::WouldBlock => None,
			},
		}
	}

	/// Locks this `RwLock` with exclusive write access, blocking the current thread until it can be
	/// acquired.
	///
	/// *See [`StdRwLock::write`]*
	pub fn write(&self) -> RwLockWriteGuard<'_, T> {
		match self.0.write() {
			Ok(guard) => guard,
			Err(poisoned) => poisoned.into_inner(),
		}
	}

	/// Attempts to lock this `RwLock` with exclusive write access.
	///
	/// *See [`StdRwLock::try_write`]*
	pub fn try_write(&self) -> Option<RwLockWriteGuard<'_, T>> {
		match self.0.try_write() {
			Ok(guard) => Some(guard),
			Err(err) => match err {
				TryLockError::Poisoned(poisoned) => Some(poisoned.into_inner()),
				TryLockError::WouldBlock => None,
			},
		}
	}

	/// Consumes this `RwLock`, returning the underlying data.
	///
	/// *See [`StdRwLock::into_inner`]*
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
	/// *See [`StdRwLock::get_mut`]*
	pub fn get_mut(&mut self) -> &mut T {
		match self.0.get_mut() {
			Ok(inner) => inner,
			Err(poisoned) => poisoned.into_inner(),
		}
	}
}

impl<T: Default> Default for RwLock<T> {
	fn default() -> Self {
		Self(StdRwLock::default())
	}
}

impl<T> From<T> for RwLock<T> {
	fn from(value: T) -> Self {
		Self(StdRwLock::from(value))
	}
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for RwLock<T> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		self.0.fmt(f)
	}
}

#[cfg(feature = "serde")]
impl<T: ?Sized + serde::Serialize> serde::Serialize for RwLock<T> {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer,
	{
		self.0.serialize(serializer)
	}
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for RwLock<T> {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>,
	{
		Ok(Self(StdRwLock::deserialize(deserializer)?))
	}
}
