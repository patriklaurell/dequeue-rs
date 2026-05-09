use crate::Dequeue;

pub struct UnsafeDequeue<T> {
    pub head: *mut Item<T>,
    pub tail: *mut Item<T>,
}

pub struct Item<T> {
    value: T,
    next: *mut Item<T>,
    prev: *mut Item<T>,
}

impl<T> UnsafeDequeue<T> {
    pub fn new() -> Self {
        Self {
            head: std::ptr::null_mut(),
            tail: std::ptr::null_mut(),
        }
    }
}

impl<T> Drop for UnsafeDequeue<T> {
    fn drop(&mut self) {
        let mut current = self.head;

        while !current.is_null() {
            let next = unsafe { (*current).next };

            drop(unsafe { Box::from_raw(current) });

            current = next;
        }
    }
}

impl<T> Dequeue<T> for UnsafeDequeue<T> {
    fn append(&mut self, value: T) {
        let item_ptr = Box::into_raw(Box::new(Item {
            value,
            next: std::ptr::null_mut(),
            prev: self.tail,
        }));

        if !self.tail.is_null() {
            unsafe { (*self.tail).next = item_ptr };
        }

        self.tail = item_ptr;

        if self.head.is_null() {
            self.head = item_ptr;
        }
    }

    fn prepend(&mut self, value: T) {
        let item_ptr = Box::into_raw(Box::new(Item {
            value,
            next: self.head,
            prev: std::ptr::null_mut(),
        }));

        if !self.head.is_null() {
            unsafe { (*self.head).prev = item_ptr };
        }

        self.head = item_ptr;

        if self.tail.is_null() {
            self.tail = item_ptr;
        }
    }

    fn pop(&mut self) -> Option<T> {
        if self.head.is_null() {
            assert!(self.tail.is_null());
            return None;
        }

        let item_ptr = self.head;

        // SAFETY: self.head is not null
        self.head = unsafe { (*item_ptr).next };

        if self.head.is_null() {
            // We removed the last element and need to set both head and tail to null
            self.tail = std::ptr::null_mut();
        } else {
            // SAFETY: self.head is not null
            unsafe { (*self.head).prev = std::ptr::null_mut() };
        }

        // SAFETY: item_ptr is not null
        let boxed = unsafe { Box::from_raw(item_ptr) };
        let Item { value, .. } = *boxed;

        return Some(value);
    }

    fn pop_end(&mut self) -> Option<T> {
        if self.tail.is_null() {
            assert!(self.head.is_null());
            return None;
        }

        let item_ptr = self.tail;

        // SAFETY: self.tail is not null
        self.tail = unsafe { (*self.tail).prev };

        if self.tail.is_null() {
            // We removed the last element and need to set both head and tail to null
            self.head = std::ptr::null_mut();
        } else {
            // SAFETY: self.tail is not null
            unsafe { (*self.tail).next = std::ptr::null_mut() };
        }

        // SAFETY: self.tail is not null
        let boxed = unsafe { Box::from_raw(item_ptr) };
        let Item { value, .. } = *boxed;

        return Some(value);
    }

    fn is_empty(&self) -> bool {
        self.tail.is_null() && self.head.is_null()
    }

    fn peak_start(&self) -> Option<Box<dyn std::ops::Deref<Target = T> + '_>> {
        if self.head.is_null() {
            None
        } else {
            unsafe {
                self.head
                    .as_ref()
                    .map(|i| Box::new(&i.value) as Box<dyn std::ops::Deref<Target = T> + '_>)
            }
        }
    }

    fn peak_end(&self) -> Option<Box<dyn std::ops::Deref<Target = T> + '_>> {
        if self.tail.is_null() {
            None
        } else {
            unsafe {
                self.tail
                    .as_ref()
                    .map(|i| Box::new(&i.value) as Box<dyn std::ops::Deref<Target = T> + '_>)
            }
        }
    }
}
