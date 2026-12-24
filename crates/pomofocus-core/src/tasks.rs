//! Task list and its rules.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub tag: String,
    pub due: String,
    pub estimate: u32,
    pub pomos: u32,
    pub done: bool,
}

impl Task {
    /// Q3: the tag and due date line shown under the title, if either is set.
    pub fn details(&self) -> Option<String> {
        let parts: Vec<&str> = [self.tag.trim(), self.due.trim()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        (!parts.is_empty()).then(|| parts.join("  "))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskList {
    pub items: Vec<Task>,
    pub active: Option<u64>,
}

impl TaskList {
    /// Adds or replaces a task. A new task becomes the active one.
    pub fn save(&mut self, mut task: Task) -> bool {
        task.title = task.title.trim().chars().take(100).collect();
        task.estimate = task.estimate.clamp(1, 8);
        if task.title.is_empty() {
            return false;
        }
        match self.items.iter_mut().find(|t| t.id == task.id) {
            Some(old) => *old = task,
            None => {
                task.id = self.items.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                self.active = Some(task.id);
                self.items.push(task);
            }
        }
        true
    }

    pub fn delete(&mut self, id: u64) {
        self.items.retain(|t| t.id != id);
        if self.active == Some(id) {
            self.active = self.items.first().map(|t| t.id);
        }
    }

    pub fn toggle_done(&mut self, id: u64) {
        if let Some(t) = self.items.iter_mut().find(|t| t.id == id) {
            t.done = !t.done;
            if t.done {
                t.pomos = t.pomos.max(t.estimate);
            }
        }
    }

    /// Q1: removes the finished tasks (the original checked the unfinished ones).
    pub fn clear_completed(&mut self) {
        let done: Vec<u64> = self.items.iter().filter(|t| t.done).map(|t| t.id).collect();
        done.into_iter().for_each(|id| self.delete(id));
    }

    pub fn active_title(&self) -> &str {
        let active = self.items.iter().find(|t| Some(t.id) == self.active);
        active.map_or("", |t| t.title.as_str())
    }

    /// Counts a finished focus session on the active task.
    pub fn credit(&mut self, auto_check: bool) {
        let active = self.active;
        if let Some(t) = self.items.iter_mut().find(|t| Some(t.id) == active) {
            t.pomos += 1;
            t.done |= auto_check && t.pomos >= t.estimate;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(titles: &[&str]) -> TaskList {
        let mut l = TaskList::default();
        for t in titles {
            l.save(Task {
                title: (*t).into(),
                ..Task::default()
            });
        }
        l
    }

    #[test]
    fn q1_clear_completed_removes_only_done() {
        let mut l = list(&["a", "b"]);
        l.toggle_done(1);
        l.clear_completed();
        assert_eq!(l.items.len(), 1);
        assert_eq!(l.items[0].title, "b");
    }

    #[test]
    fn q3_details_show_tag_and_due() {
        let mut task = Task::default();
        assert_eq!(task.details(), None);
        task.due = "2026-12-31".into();
        assert_eq!(task.details().as_deref(), Some("2026-12-31"));
        task.tag = "docs".into();
        assert_eq!(task.details().as_deref(), Some("docs  2026-12-31"));
    }

    #[test]
    fn add_delete_and_credit() {
        let mut l = list(&["a", "b", "  "]);
        assert_eq!((l.items.len(), l.active_title()), (2, "b"));
        l.delete(2);
        l.credit(true);
        assert!(l.items[0].done);
        assert_eq!(l.items[0].pomos, 1);
    }
}
