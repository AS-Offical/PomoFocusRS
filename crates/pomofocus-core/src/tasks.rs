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
    pub project: String,
    pub note: String,
    /// Notion page id of an imported task.
    pub source_id: String,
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
    pub projects: Vec<String>,
    pub templates: Vec<Task>,
}

/// True for an empty string or a real calendar date written as YYYY-MM-DD.
pub fn valid_due(due: &str) -> bool {
    if due.is_empty() {
        return true;
    }
    let parts: Vec<&str> = due.split('-').collect();
    let [y, m, d] = parts[..] else { return false };
    if (y.len(), m.len(), d.len()) != (4, 2, 2) {
        return false;
    }
    let (Ok(y), Ok(m), Ok(d)) = (y.parse::<u32>(), m.parse::<u32>(), d.parse::<u32>()) else {
        return false;
    };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&d)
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

    pub fn add_project(&mut self, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || self.projects.iter().any(|p| p == name) {
            return false;
        }
        self.projects.push(name.into());
        true
    }

    pub fn remove_project(&mut self, name: &str) {
        self.projects.retain(|p| p != name);
        for task in self.items.iter_mut().filter(|t| t.project == name) {
            task.project.clear();
        }
    }

    pub fn save_template(&mut self, task: &Task) -> bool {
        let mut template = task.clone();
        template.title = template.title.trim().chars().take(100).collect();
        if template.title.is_empty() {
            return false;
        }
        (template.id, template.pomos, template.done) = (0, 0, false);
        self.templates.push(template);
        true
    }

    /// Creates a fresh task from a template and makes it active.
    pub fn use_template(&mut self, index: usize) -> bool {
        self.templates
            .get(index)
            .cloned()
            .is_some_and(|task| self.save(task))
    }

    /// Unfinished tasks first, then by age.
    pub fn sort(&mut self) {
        self.items.sort_by_key(|t| (t.done, t.id));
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
    fn projects_are_unique_and_removal_clears_tasks() {
        let mut l = list(&["a"]);
        assert!(l.add_project(" Thesis "));
        assert!(!l.add_project("Thesis"));
        l.items[0].project = "Thesis".into();
        l.remove_project("Thesis");
        assert!(l.projects.is_empty() && l.items[0].project.is_empty());
    }

    #[test]
    fn templates_make_fresh_tasks() {
        let mut l = list(&["a"]);
        let mut done = l.items[0].clone();
        (done.pomos, done.done) = (3, true);
        assert!(l.save_template(&done));
        assert!(l.use_template(0));
        let new = &l.items[1];
        assert_eq!(
            (new.id, new.pomos, new.done, l.active),
            (2, 0, false, Some(2))
        );
        assert!(!l.use_template(9));
    }

    #[test]
    fn sort_puts_finished_last() {
        let mut l = list(&["a", "b"]);
        l.toggle_done(1);
        l.sort();
        assert_eq!(l.items[0].id, 2);
    }

    #[test]
    fn due_dates_are_checked() {
        for ok in ["", "2026-12-31", "2028-02-29"] {
            assert!(valid_due(ok), "{ok}");
        }
        for bad in [
            "tomorrow",
            "2026-02-29",
            "2026-13-01",
            "2026-1-1",
            "2026-04-31",
        ] {
            assert!(!valid_due(bad), "{bad}");
        }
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
