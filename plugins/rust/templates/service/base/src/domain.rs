//! Business rules. Knows nothing about HTTP.

use std::sync::atomic::{AtomicU64, Ordering};

/// A validated request to create an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewItem {
    pub name: String,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: u64,
    pub name: String,
    pub quantity: u32,
}

/// Creates items with sequential ids. Replace the counter with a repository when persistence is added.
#[derive(Debug, Default)]
pub struct ItemService {
    next_id: AtomicU64,
}

impl ItemService {
    pub fn create(&self, new_item: NewItem) -> Item {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        Item {
            id,
            name: new_item.name,
            quantity: new_item.quantity,
        }
    }
}
