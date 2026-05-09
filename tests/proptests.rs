use dequeue_rs::{Dequeue, not_safe::UnsafeDequeue};
use proptest::prelude::*;

proptest! {
    #[test]
    fn unsafe_dequeue_appends_to_end_pops_from_start(xs in prop::collection::vec(any::<u32>(), 10)) {
        let mut deq = UnsafeDequeue::new();
        let expected = xs.clone();
        for x in xs {
            deq.append(x);
        }
        for exp in expected {
            assert_eq!(deq.pop(), Some(exp));
        }
        assert_eq!(deq.pop(), None);
    }
}
