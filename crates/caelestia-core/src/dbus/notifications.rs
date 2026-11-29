//! Desktop notification data model and bounded history store (`org.freedesktop.Notifications`).

use std::collections::VecDeque;

/// Single desktop notification record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifData {
    pub id: u32,
    pub app_name: String,
    pub app_icon: String,
    pub summary: String,
    pub body: String,
    pub urgency: u8,
    pub transient: bool,
    pub actions: Vec<(String, String)>,
}

/// Bounded notification history ring buffer (evicts oldest on overflow).
#[derive(Debug, Clone)]
pub struct NotificationStore {
    max_entries: usize,
    next_id: u32,
    entries: VecDeque<NotifData>,
}

impl NotificationStore {
    #[must_use]
    pub fn new(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(1),
            next_id: 1,
            entries: VecDeque::with_capacity(max_entries.min(256)),
        }
    }

    /// Inserts or replaces a notification and returns its assigned ID.
    pub fn push(&mut self, replaces_id: u32, mut notif: NotifData) -> u32 {
        let id = if replaces_id != 0 {
            self.dismiss(replaces_id);
            replaces_id
        } else {
            let assigned = self.next_id;
            self.next_id = self.next_id.wrapping_add(1).max(1);
            assigned
        };
        notif.id = id;
        if self.entries.len() >= self.max_entries {
            self.entries.pop_back();
        }
        self.entries.push_front(notif);
        id
    }

    pub fn dismiss(&mut self, id: u32) -> bool {
        if let Some(pos) = self.entries.iter().position(|n| n.id == id) {
            self.entries.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &NotifData> {
        self.entries.iter()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
