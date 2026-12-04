//! A pointer that stores extra data in bits that are unused due to alignment.

/// A pointer that stores extra data.
pub struct TaggedConstPtr<T> {
    ptr: *const T,
}

impl<T> TaggedConstPtr<T> {
    /// The max value that can be written into the tag.
    pub const MAX: usize = align_of::<T>() - 1;

    /// Creates a new tagged pointer from a normal one with the tag value set to 0.
    pub const fn new_zero(ptr: *const T) -> Self {
        Self { ptr }
    }

    /// Creates a new tagged pointer from a normal one and a tag.
    pub fn new(value: *const T, tag: usize) -> Self {
        let mut new = Self::new_zero(value);
        new.set_tag(tag);
        new
    }

    #[inline]
    fn clean(&self) -> *const T {
        self.ptr.map_addr(|a| a & !Self::MAX)
    }

    /// Gets the original pointer.
    #[inline]
    #[must_use]
    pub fn original(&self) -> *const T {
        self.clean()
    }

    /// Sets the value of the tag.
    ///
    /// # Panics
    ///
    /// Panics if value is higher than `Self::MAX`.
    pub fn set_tag(&mut self, value: usize) {
        assert!(value <= Self::MAX, "value > max ({value} > {})", Self::MAX);
        self.ptr = self.clean().map_addr(|a| a | value);
    }

    /// Gets the value of the tag.
    #[must_use]
    pub fn get_tag(&self) -> usize {
        self.ptr.addr() & Self::MAX
    }
}

#[cfg(test)]
#[allow(clippy::cast_possible_truncation)]
mod tests {
    use std::array;

    use super::*;

    #[test]
    fn test() {
        let a: [u32; 256] = std::hint::black_box(array::from_fn(|i| i as u32));
        assert_eq!(align_of_val(&a), 4);

        let f = &a[17];
        assert_eq!(*f, 17);

        let mut f = TaggedConstPtr::new_zero(f);
        assert_eq!(TaggedConstPtr::<u32>::MAX, 3);

        assert_eq!(unsafe { *f.original() }, 17);
        assert_eq!(f.get_tag(), 0);
        f.set_tag(1);
        assert_eq!(unsafe { *f.original() }, 17);
        assert_eq!(f.get_tag(), 1);
    }
}
