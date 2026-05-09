use std::ops::Deref;

pub mod indexed;
pub mod safe;
pub mod not_safe;

pub trait Dequeue<T> {
    fn append(&mut self, value: T);
    fn prepend(&mut self, value: T);
    fn pop(&mut self) -> Option<T>;
    fn pop_end(&mut self) -> Option<T>;
    fn is_empty(&self) -> bool;
    fn peak_start(&self) -> Option<Box<dyn Deref<Target = T> + '_>>;
    fn peak_end(&self) -> Option<Box<dyn Deref<Target = T> + '_>>;
}

#[cfg(test)]
mod tests {
    use test_case::test_case;

    use crate::{Dequeue, indexed::IndexedDequeue, not_safe::UnsafeDequeue, safe::SafeDequeue};

    fn safe_u32() -> Box<dyn Dequeue<u32>> {
        Box::new(SafeDequeue::<u32>::new())
    }

    fn indexed_u32() -> Box<dyn Dequeue<u32>> {
        Box::new(IndexedDequeue::<u32>::new())
    }

    fn unsafe_u32() -> Box<dyn Dequeue<u32>> {
        Box::new(UnsafeDequeue::<u32>::new())
    }

    #[test_case(safe_u32)]
    #[test_case(indexed_u32)]
    #[test_case(unsafe_u32)]
    fn test_is_empty(make_dequeue: fn() -> Box<dyn Dequeue<u32>>) {
        let mut deq = make_dequeue();

        assert!(deq.is_empty());

        deq.append(1);

        assert!(!deq.is_empty());
    }

    #[test_case(safe_u32)]
    #[test_case(indexed_u32)]
    #[test_case(unsafe_u32)]
    fn test_append(make_dequeue: fn() -> Box<dyn Dequeue<u32>>) {
        let mut deq = make_dequeue();

        deq.append(1);

        assert_eq!(**deq.peak_start().unwrap(), 1);
        assert_eq!(**deq.peak_end().unwrap(), 1);

        deq.append(2);

        assert_eq!(**deq.peak_start().unwrap(), 1);
        assert_eq!(**deq.peak_end().unwrap(), 2);
    }

    #[test_case(safe_u32)]
    #[test_case(indexed_u32)]
    #[test_case(unsafe_u32)]
    fn test_append_and_pop_start(make_dequeue: fn() -> Box<dyn Dequeue<u32>>) {
        let mut deq = make_dequeue();

        deq.append(1);
        deq.append(2);
        deq.append(3);

        assert_eq!(deq.pop(), Some(1));
        assert_eq!(deq.pop(), Some(2));
        assert_eq!(deq.pop(), Some(3));
    }

    #[test_case(safe_u32)]
    #[test_case(indexed_u32)]
    #[test_case(unsafe_u32)]
    fn test_prepend_and_pop_start(make_dequeue: fn() -> Box<dyn Dequeue<u32>>) {
        let mut deq = make_dequeue();

        deq.prepend(1);
        deq.prepend(2);
        deq.prepend(3);

        assert_eq!(deq.pop(), Some(3));
        assert_eq!(deq.pop(), Some(2));
        assert_eq!(deq.pop(), Some(1));
    }

    #[test_case(safe_u32)]
    #[test_case(indexed_u32)]
    #[test_case(unsafe_u32)]
    fn test_append_and_pop_end(make_dequeue: fn() -> Box<dyn Dequeue<u32>>) {
        let mut deq = make_dequeue();

        deq.append(1);
        deq.append(2);
        deq.append(3);

        assert_eq!(deq.pop_end(), Some(3));
        assert_eq!(deq.pop_end(), Some(2));
        assert_eq!(deq.pop_end(), Some(1));
    }

    #[test_case(safe_u32)]
    #[test_case(indexed_u32)]
    #[test_case(unsafe_u32)]
    fn test_prepend_and_pop_end(make_dequeue: fn() -> Box<dyn Dequeue<u32>>) {
        let mut deq = make_dequeue();

        deq.prepend(1);
        deq.prepend(2);
        deq.prepend(3);

        assert_eq!(deq.pop_end(), Some(1));
        assert_eq!(deq.pop_end(), Some(2));
        assert_eq!(deq.pop_end(), Some(3));
    }
}
