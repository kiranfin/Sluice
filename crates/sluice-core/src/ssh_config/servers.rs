//! The profiles that the settings make, with the jump hosts linked.

mod hop;
mod login;

use std::collections::HashMap;

use super::{
    LeftOut, LeftOutReason, LocalAccount, SshFiles, SshImport,
    load::Entry,
    options::{Options, Proxy, options},
};
use crate::{IgnoreRules, ImportedServer, Protocol, ServerIcon, ServerId, ServerProfile};
use hop::Hop;

pub(super) fn servers(
    entries: &[Entry],
    account: &LocalAccount,
    files: &dyn SshFiles,
) -> SshImport {
    let mut names = Vec::new();
    literal_names(entries, &mut names);
    let mut builder = Builder {
        entries,
        account,
        files,
        names: &names,
        done: HashMap::new(),
        passing: Vec::new(),
        import: SshImport::default(),
    };
    for name in &names {
        if let Err(reason) = builder.entry(name) {
            let name = name.clone();
            builder.import.left_out.push(LeftOut { name, reason });
        }
    }
    builder.import
}

/// The names after `Host` that are no patterns, once each, in the order they appear.
fn literal_names(entries: &[Entry], names: &mut Vec<String>) {
    for entry in entries {
        match entry {
            Entry::Host(patterns) => {
                for name in patterns {
                    let pattern = name.starts_with('!') || name.contains(['*', '?']);
                    if !pattern && !names.contains(name) {
                        names.push(name.clone());
                    }
                }
            }
            Entry::Include(included) => literal_names(included, names),
            _ => {}
        }
    }
}

struct Builder<'a> {
    entries: &'a [Entry],
    account: &'a LocalAccount,
    files: &'a dyn SshFiles,
    names: &'a [String],
    /// What became of the names that are through.
    done: HashMap<String, Result<ServerId, LeftOutReason>>,
    /// The names on the way that is being followed, to notice a circle.
    passing: Vec<String>,
    import: SshImport,
}

impl Builder<'_> {
    /// The server of a name after `Host`, built once.
    fn entry(&mut self, name: &str) -> Result<ServerId, LeftOutReason> {
        if let Some(done) = self.done.get(name) {
            return done.clone();
        }
        let built = self.follow(&Hop::named(name), None);
        let built = built.map(|profile| self.add(profile));
        self.done.insert(name.to_owned(), built.clone());
        built
    }

    /// The profile for `hop`. `before` replaces the jump host the configuration names.
    fn follow(
        &mut self,
        hop: &Hop,
        before: Option<&ServerId>,
    ) -> Result<ServerProfile, LeftOutReason> {
        if self.passing.contains(&hop.host) {
            return Err(LeftOutReason::Circle);
        }
        self.passing.push(hop.host.clone());
        let profile = self.profile(hop, before);
        self.passing.pop();
        profile
    }

    fn profile(
        &mut self,
        hop: &Hop,
        before: Option<&ServerId>,
    ) -> Result<ServerProfile, LeftOutReason> {
        let options = options(self.entries, &hop.host);
        if options.depends_on_match {
            return Err(LeftOutReason::Match);
        }
        let jump = match (&options.proxy, before) {
            (_, Some(before)) => Some(before.clone()),
            (Some(Proxy::Command), None) => return Err(LeftOutReason::ProxyCommand),
            (Some(Proxy::Jump(hops)), None) => Some(self.jumps(hops)?),
            (Some(Proxy::Direct) | None, None) => None,
        };
        self.fill(hop, &options, jump)
    }

    fn fill(
        &self,
        hop: &Hop,
        options: &Options,
        jump: Option<ServerId>,
    ) -> Result<ServerProfile, LeftOutReason> {
        let host = options.host_name.as_ref().map_or_else(
            || hop.host.clone(),
            |name| name.replace("%h", &hop.host).replace("%%", "%"),
        );
        let port = match hop.port.as_ref().or(options.port.as_ref()) {
            Some(port) => port.parse().ok().filter(|&port| port > 0),
            None => Some(Protocol::Sftp.default_port()),
        };
        let user = hop.user.as_ref().or(options.user.as_ref());
        let user = user.unwrap_or(&self.account.user).clone();
        let login = login::login(&options.identity_files, &host, self.account, self.files);
        Ok(ServerProfile {
            id: ServerId::new(),
            name: hop.host.clone(),
            group: None,
            production: false,
            protocol: Protocol::Sftp,
            host,
            port: port.ok_or(LeftOutReason::Port)?,
            user,
            login,
            jump,
            local_dir: None,
            remote_dir: None,
            web_address: None,
            commands: Vec::new(),
            after_upload: None,
            more_pairs: Vec::new(),
            bookmarks: Vec::new(),
            ignore: IgnoreRules::default(),
            upload_on_save: false,
            no_versions: false,
            icon: ServerIcon::default(),
            color: 0,
            last_connected: None,
        })
    }

    fn add(&mut self, profile: ServerProfile) -> ServerId {
        let id = profile.id.clone();
        self.import.servers.push(ImportedServer {
            profile,
            password: None,
            locked: false,
        });
        id
    }
}
