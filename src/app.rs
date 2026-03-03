use crate::data::{
    context::{self, ContextInfo},
    sessions::{self, Session},
    stats::{self, Stats},
    tasks::{self, Task},
};

#[derive(Debug, Default)]
pub struct App {
    pub sessions: Vec<Session>,
    pub selected: usize,
    pub tasks: Vec<Task>,
    pub context: Option<ContextInfo>,
    pub stats: Stats,
    pub status_msg: Option<String>,
}

impl App {
    pub fn new() -> Self {
        App::default()
    }

    /// Refresh all data from disk and process state.
    pub fn refresh(&mut self) {
        self.sessions = sessions::get_sessions();
        self.stats = stats::get_stats();

        // Clamp selection
        if !self.sessions.is_empty() && self.selected >= self.sessions.len() {
            self.selected = self.sessions.len() - 1;
        }

        self.refresh_selected_session();
        self.status_msg = None;
    }

    /// Re-read tasks and context for the currently selected session.
    pub fn refresh_selected_session(&mut self) {
        if let Some(session) = self.sessions.get(self.selected) {
            if let Some(ref sid) = session.session_id.clone() {
                self.tasks = tasks::get_tasks_for_session(sid);
                self.context = context::get_context(sid);
            } else {
                self.tasks = vec![];
                self.context = None;
            }
        } else {
            self.tasks = vec![];
            self.context = None;
        }
    }

    pub fn select_next(&mut self) {
        if self.sessions.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.sessions.len();
        self.refresh_selected_session();
    }

    pub fn select_prev(&mut self) {
        if self.sessions.is_empty() {
            return;
        }
        if self.selected == 0 {
            self.selected = self.sessions.len() - 1;
        } else {
            self.selected -= 1;
        }
        self.refresh_selected_session();
    }

    /// Currently selected session, if any.
    pub fn selected_session(&self) -> Option<&Session> {
        self.sessions.get(self.selected)
    }

    /// The currently active task for the selected session.
    pub fn current_task(&self) -> Option<&Task> {
        tasks::current_task(&self.tasks)
    }
}
