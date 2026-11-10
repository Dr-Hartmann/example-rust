use crate::domain::Action;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

#[derive(Clone, Default)]
pub struct Database {
    pub inner: Arc<RwLock<HashMap<Uuid, Action>>>,
}

impl Database {
    pub fn init() -> Database {
        let db = Database::default();
        db.create(
            Action::builder()
                .action("пойти")
                .created_at(chrono::Utc::now())
                .build(),
        );
        db.create(
            Action::builder()
                .action("сесть")
                .created_at(chrono::Utc::now())
                .build(),
        );
        db
    }
}

impl Database {
    pub fn create(&self, item: Action) -> Action {
        self._insert(item.id, item)
    }

    pub fn update(&self, id: Uuid, mut item: Action) -> Action {
        let a = self.get(id);
        if let Some(v) = a {
            item.created_at = v.created_at;
        }
        self._insert(id, item)
    }

    pub fn list(&self) -> Vec<Action> {
        self.inner.read().unwrap().values().cloned().collect() // TODO
    }

    pub fn get(&self, id: Uuid) -> Option<Action> {
        self.inner.read().unwrap().get(&id).cloned() // TODO
    }

    pub fn delete(&self, id: Uuid) -> bool {
        self.inner.write().unwrap().remove(&id).is_some() // TODO
    }

    pub fn _insert(&self, id: Uuid, item: Action) -> Action {
        self.inner.write().unwrap().insert(id, item.clone()); // TODO
        item
    }
}
