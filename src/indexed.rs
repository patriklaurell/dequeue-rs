use std::fmt::Debug;

use crate::Dequeue;

#[derive(Debug)]
pub struct IndexedDequeue<T: Default + Debug> {
    items: Vec<Item<T>>,
    pub head: Option<usize>,
    pub tail: Option<usize>
}

#[derive(Default, Debug)]
struct Item<T: Default + Debug> {
    value: T,
    next: Option<usize>,
    prev: Option<usize>
}

impl<T: Default + Debug> IndexedDequeue<T> {
    pub fn new() -> Self {
        Self {
            items: vec![],
            head: None,
            tail: None
        }
    }
}

impl<T: Default + Debug> Dequeue<T> for IndexedDequeue<T> {
    fn append(&mut self, value: T) {
        self.items.push(Item {
            value,
            next: None,
            prev: self.tail
        });

        let new_i = self.items.len()-1;

        if let Some(i) = self.tail {
            self.items[i].next = Some(new_i);
        }

        self.tail = Some(new_i);

        if self.head.is_none() {
            self.head = self.tail.clone();
        }
    }

    fn prepend(&mut self, value: T) {
        self.items.push(Item {
            value,
            next: self.head,
            prev: None
        });

        let new_i = self.items.len()-1;

        if let Some(i) = self.head {
            self.items[i].prev = Some(new_i);
        }
        self.head = Some(new_i);

        if self.tail.is_none() {
            self.tail = self.head.clone();
        }
    }

    fn pop(&mut self) -> Option<T> {
        println!("self = {:?}", self);
        let i = self.head?;
        let item = std::mem::take(&mut self.items[i]);
        println!("item = {:?}", item);
        self.head = item.next;

        Some(item.value)
    }

    fn pop_end(&mut self) -> Option<T> {
        let i = self.tail?;
        let item = std::mem::take(&mut self.items[i]);
        self.tail = item.prev;

        Some(item.value)
    }

    fn is_empty(&self) -> bool {
        self.head.is_none() && self.tail.is_none()
    }

    fn peak_start(&self) -> Option<Box<dyn std::ops::Deref<Target = T> + '_>> {
        let i = self.head?;
        
        Some(Box::new(&self.items[i].value))
    }

    fn peak_end(&self) -> Option<Box<dyn std::ops::Deref<Target = T> + '_>> {
        let i = self.tail?;
        
        Some(Box::new(&self.items[i].value))
    }

}

