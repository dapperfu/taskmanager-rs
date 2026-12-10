//! eframe shell. `update` only applies snapshots that workers already produced.
//! Implements: SSS001, SSS002, SSS020, SSS027

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::backend::{ActionQueue, Collector, ProcessController};
use crate::config::Settings;
use crate::model::process::{ProcessAction, Sample};
use crate::model::snapshot::Histories;
use crate::model::snapshot::{ComponentHealth, SampleRequest, SystemSnapshot};
use crate::sampler::scheduler::Scheduler;
use crate::ui::state::{cancel_pending, reconcile_selection, ViewState};

pub struct RuntimeHandles {
    pub stop: Arc<AtomicBool>,
    pub paused: Arc<AtomicBool>,
    pub manual: Arc<AtomicBool>,
    sampler: Option<JoinHandle<()>>,
    actions: Option<JoinHandle<()>>,
}

impl Drop for RuntimeHandles {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.sampler.take() {
            let _ = h.join();
        }
        if let Some(h) = self.actions.take() {
            let _ = h.join();
        }
    }
}

pub struct TaskApp {
    pub latest: Arc<Mutex<Option<Arc<SystemSnapshot>>>>,
    pub view: ViewState,
    pub settings: Settings,
    pub histories: Histories,
    pub status: String,
    pub save_on_exit: bool,
    pub handles: RuntimeHandles,
    pub queue: Arc<Mutex<ActionQueue>>,
    started: Instant,
}

impl TaskApp {
    pub fn spawn(
        mut collector: Box<dyn Collector>,
        mut controller: Box<dyn ProcessController>,
        settings: Settings,
        save_on_exit: bool,
    ) -> Self {
        let latest = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let paused = Arc::new(AtomicBool::new(false));
        let manual = Arc::new(AtomicBool::new(false));
        let queue = Arc::new(Mutex::new(ActionQueue::default()));
        let latest_s = Arc::clone(&latest);
        let stop_s = Arc::clone(&stop);
        let paused_s = Arc::clone(&paused);
        let manual_s = Arc::clone(&manual);
        let refresh = settings.refresh.effective();
        let sampler = thread::spawn(move || {
            let mut sched = Scheduler::new(refresh, 0);
            let mut last = Instant::now();
            let mut seq_clock = 0u64;
            while !stop_s.load(Ordering::Relaxed) {
                seq_clock = seq_clock.saturating_add(50_000_000);
                let due = sched.poll(seq_clock);
                let once = manual_s.swap(false, Ordering::Relaxed);
                let is_paused = paused_s.load(Ordering::Relaxed);
                if is_paused && !once {
                    thread::sleep(Duration::from_millis(50));
                    continue;
                }
                if !due && !once {
                    thread::sleep(Duration::from_millis(20));
                    continue;
                }
                let elapsed = last.elapsed().as_secs_f64().max(0.001);
                last = Instant::now();
                let request = SampleRequest {
                    root: "/proc".into(),
                    include_remote_mounts: false,
                    clk_tck: clk_tck(),
                    elapsed_secs: elapsed,
                };
                if let Ok(mut snap) = collector.collect(&request) {
                    snap.paused = is_paused;
                    snap.cadence = refresh;
                    if is_paused {
                        snap.health = ComponentHealth::Stale(
                            crate::error::UnavailableReason::Other("paused".into()),
                        );
                    }
                    *latest_s.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(snap));
                }
                sched.finish();
                if is_paused {
                    // Resume must reseed. The collector keeps baselines; a pause gap is marked stale.
                }
            }
        });
        let queue_a = Arc::clone(&queue);
        let stop_a = Arc::clone(&stop);
        let actions = thread::spawn(move || {
            while !stop_a.load(Ordering::Relaxed) {
                let next = queue_a.lock().unwrap_or_else(|e| e.into_inner()).pop();
                if let Some((key, action)) = next {
                    let _ = controller.execute(key, action);
                } else {
                    thread::sleep(Duration::from_millis(20));
                }
            }
        });
        Self {
            latest,
            view: ViewState::default(),
            settings,
            histories: Histories::default(),
            status: "starting".into(),
            save_on_exit,
            handles: RuntimeHandles {
                stop,
                paused,
                manual,
                sampler: Some(sampler),
                actions: Some(actions),
            },
            queue,
            started: Instant::now(),
        }
    }

    pub fn apply_latest(&mut self) {
        let snap = self
            .latest
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(snap) = snap {
            reconcile_selection(&mut self.view, &snap);
            let t = Duration::from_nanos(snap.monotonic_ns);
            if let Sample::Known(v) = snap.cpu_total {
                self.histories.cpu.push(t, Sample::Known(v));
            } else {
                self.histories.cpu.push(
                    t,
                    Sample::Unknown(crate::error::UnavailableReason::NoBaseline),
                );
            }
            self.status = format!(
                "seq {} age {:.1}s {}",
                snap.sequence,
                self.started.elapsed().as_secs_f64(),
                if snap.paused { "paused" } else { "live" }
            );
        }
    }

    pub fn enqueue(
        &self,
        key: crate::model::process::ProcessKey,
        action: ProcessAction,
    ) -> Result<(), crate::error::ActionError> {
        self.queue
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(key, action)
    }

    pub fn cancel(&mut self) {
        cancel_pending(&mut self.view);
    }
}

fn clk_tck() -> u64 {
    rustix::param::clock_ticks_per_second()
}

pub fn install_theme(ctx: &egui::Context, theme: crate::config::ThemeChoice) {
    match theme {
        crate::config::ThemeChoice::Light => ctx.set_theme(egui::ThemePreference::Light),
        crate::config::ThemeChoice::Dark => ctx.set_theme(egui::ThemePreference::Dark),
        crate::config::ThemeChoice::System => ctx.set_theme(egui::ThemePreference::System),
    }
}
