use std::time::{Duration, Instant};
use std::collections::VecDeque;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Board {
    Home,
    System,
    Network,
    Dev,
}

impl Board {
    pub const ALL: &'static [Board] = &[
        Board::Home,
        Board::System,
        Board::Network,
        Board::Dev,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Board::Home => "Home",
            Board::System => "System",
            Board::Network => "Network",
            Board::Dev => "Dev",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProcRow {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub mem_mb: u64,
}

#[derive(Debug, Clone)]
pub struct History {
    cap: usize,
    data: VecDeque<u64>,
}

impl History {
    pub fn new(cap: usize) -> Self {
        Self { cap, data: VecDeque::with_capacity(cap) }
    }

    pub fn push(&mut self, v: u64) {
        if self.data.len() == self.cap {
            self.data.pop_front();
        }
        self.data.push_back(v);
    }

    pub fn as_vec(&self) -> Vec<u64> {
        self.data.iter().copied().collect()
    }
}

#[derive(Debug, Clone)]
pub struct MetricsSnapshot {
    pub cpu_usage: f32,
    pub mem_used_mb: u64,
    pub mem_total_mb: u64,
    pub load_1: f64,
    pub updated_at: Instant,
}

impl Default for MetricsSnapshot {
    fn default() -> Self {
        Self {
            cpu_usage: 0.0,
            mem_used_mb: 0,
            mem_total_mb: 0,
            load_1: 0.0,
            updated_at: Instant::now(),
        }
    }
}

#[derive(Debug)]
pub struct AppState {
    pub should_quit: bool,
    pub board: Board,
    pub metrics: MetricsSnapshot,
    pub tick_rate: Duration,
    pub cpu_hist: History,
    pub mem_hist: History,
    pub top_procs: Vec<ProcRow>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            should_quit: false,
            board: Board::Home,
            metrics: MetricsSnapshot::default(),
            tick_rate: Duration::from_millis(33),
            cpu_hist: History::new(60),
            mem_hist: History::new(60),
            top_procs: Vec::new(),
        }
    }
}