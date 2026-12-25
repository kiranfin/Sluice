//! Changing rights on the invented server, with the rules the real one follows.

use std::sync::atomic::Ordering;

use sluice_core::ModeChange;
use sluice_remote::{Miss, Missed, ModeJob, ModeReport, ModeRun, RemoteError};

use super::server::{FakeServer, Node};

impl FakeServer {
    pub fn change_modes(&self, job: &ModeJob, run: &ModeRun) -> Result<ModeReport, RemoteError> {
        if self.no_chmod.load(Ordering::Relaxed) {
            return Err(RemoteError::ChmodUnsupported);
        }
        let mut report = ModeReport::default();
        for name in &job.names {
            let path = format!("{}/{name}", job.folder.as_str());
            self.change_one(&path, name, job.picked, &mut report);
            if let Some(inside) = job.inside {
                for (below, node) in self.below(&path) {
                    let change = if node.folder {
                        inside.folders
                    } else {
                        inside.files
                    };
                    let name = format!("{name}/{}", &below[path.len() + 1..]);
                    self.change_one(&below, &name, change, &mut report);
                }
            }
        }
        // The fake changes everything at once, so there is nothing to stop halfway.
        let _ = run;
        Ok(report)
    }

    fn below(&self, folder: &str) -> Vec<(String, Node)> {
        let inside = format!("{folder}/");
        let nodes = self.all_nodes();
        nodes
            .into_iter()
            .filter(|(path, _)| path.starts_with(&inside))
            .collect()
    }

    fn change_one(&self, path: &str, name: &str, change: ModeChange, report: &mut ModeReport) {
        let Some(mut node) = self.node(path) else {
            return;
        };
        if node.link {
            report.links += 1;
        } else if self.refused.lock().unwrap().contains(name) {
            report.missed.push(Missed {
                name: name.to_owned(),
                why: Miss::Refused(RemoteError::PermissionDenied),
            });
        } else {
            node.mode = change.apply(node.mode);
            self.put(path, node);
            report.changed += 1;
        }
    }

    /// The rights of an entry that is there.
    pub fn mode(&self, path: &str) -> u32 {
        self.node(path).unwrap().mode
    }

    /// Gives an entry these rights.
    pub fn set_mode(&self, path: &str, mode: u32) {
        let mut node: Node = self.node(path).unwrap();
        node.mode = mode;
        self.put(path, node);
    }

    /// A link to a file, as servers list it.
    pub fn add_link(&self, path: &str) {
        self.add_file(path);
        let mut node = self.node(path).unwrap();
        node.link = true;
        self.put(path, node);
    }
}
