use std::{
    cell::{Ref, RefCell},
    fmt::Debug,
    ops::Deref,
    rc::{Rc, Weak},
};

use crate::Dequeue;

#[derive(Debug)]
pub struct SafeDequeue<T: Debug> {
    pub first: Option<Rc<RefCell<Item<T>>>>,
    pub last: Option<Rc<RefCell<Item<T>>>>,
    len: usize,
}

#[derive(Debug)]
struct Item<T: Debug> {
    pub(crate) value: T,
    pub(crate) next: Option<Rc<RefCell<Item<T>>>>,
    pub(crate) prev: Option<Weak<RefCell<Item<T>>>>, // TODO: Use Rc to create mem leak and run with
}

impl<T: Debug> SafeDequeue<T> {
    pub fn new() -> Self {
        Self {
            first: None,
            last: None,
            len: 0,
        }
    }
}

impl<T: Debug> Dequeue<T> for SafeDequeue<T> {
    fn append(&mut self, value: T) {
        self.len += 1;

        let item = Rc::new(RefCell::new(Item {
            value,
            next: None,
            prev: self.last.as_ref().map(Rc::downgrade),
        }));

        match self.last.as_ref() {
            Some(last) => {
                last.borrow_mut().next = Some(Rc::clone(&item));
                self.last = Some(item);
            }
            None => {
                self.last = Some(Rc::clone(&item));
                self.first = Some(item);
            }
        };
    }

    fn prepend(&mut self, value: T) {
        self.len += 1;

        let item = Rc::new(RefCell::new(Item {
            value,
            next: self.first.clone(), //TODO: avoid clone
            prev: None,
        }));

        match self.first.as_ref() {
            Some(first) => {
                first.borrow_mut().prev = Some(Rc::downgrade(&item));
                self.first = Some(item);
            }
            None => {
                self.first = Some(Rc::clone(&item));
                self.last = Some(item)
            }
        };
    }

    fn pop(&mut self) -> Option<T> {
        self.len -= 1;

        let old_first = self.first.take()?;

        let new_first = old_first.borrow_mut().next.take();

        println!("new_first = {:?}", new_first);
        if let Some(item) = new_first.as_ref() {
            item.borrow_mut().prev = None;
        }
        self.first = new_first;

        if self.len == 0 {
            self.last = None;
        }

        println!("self = {:?}", self);

        Some(
            Rc::try_unwrap(old_first)
                .unwrap_or_else(|_| panic!("rcs remain to first"))
                .into_inner()
                .value,
        )
    }

    fn pop_end(&mut self) -> Option<T> {
        self.len -= 1;

        let old_last = self.last.take()?;

        let new_last = old_last.borrow_mut().prev.take();

        println!("new_last = {:?}", new_last);
        if let Some(item) = new_last.as_ref() {
            let new_last = item.upgrade().expect("could not upgrade weak ref");
            new_last.borrow_mut().next = None;
            self.last = Some(new_last);
        } else {
            self.first = None;
        }

        if self.len == 0 {
            self.first = None;
            self.last = None;
        }

        println!("self = {:?}", self);

        Some(
            Rc::try_unwrap(old_last)
                .unwrap_or_else(|_| panic!("rcs remain to first"))
                .into_inner()
                .value,
        )
    }

    fn is_empty(&self) -> bool {
        self.first.is_none() && self.last.is_none()
    }

    fn peak_start(&self) -> Option<Box<dyn std::ops::Deref<Target = T> + '_>> {
        self.first.as_ref().map(|item| {
            Box::new(Ref::map(item.borrow(), |item| &item.value)) as Box<dyn Deref<Target = T> + '_>
        })
    }

    fn peak_end(&self) -> Option<Box<dyn std::ops::Deref<Target = T> + '_>> {
        self.last.as_ref().map(|item| {
            Box::new(Ref::map(item.borrow(), |item| &item.value)) as Box<dyn Deref<Target = T> + '_>
        })
    }
}
