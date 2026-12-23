//! Stand-ins for the parts that would reach outside the test: the connection and the
//! password store.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use secrecy::{ExposeSecret as _, SecretString};
use sluice_app::secrets::{SecretError, SecretStore};
use sluice_core::{HostKey, ServerId};
use sluice_remote::{
    Connector, Pending, RemoteError, RemoteFs,
    ssh::{Credential, Target},
};

use super::{
    FINGERPRINT, PASSWORD,
    server::{FakeFiles, FakeServer},
};

#[derive(Default)]
pub struct MemorySecrets(pub Mutex<HashMap<String, String>>);

impl MemorySecrets {
    pub fn values(&self) -> Vec<String> {
        self.0.lock().unwrap().values().cloned().collect()
    }
}

impl SecretStore for MemorySecrets {
    fn get(&self, id: &ServerId) -> Result<Option<SecretString>, SecretError> {
        let saved = self.0.lock().unwrap().get(&id.0).cloned();
        Ok(saved.map(SecretString::from))
    }

    fn set(&self, id: &ServerId, secret: &SecretString) -> Result<(), SecretError> {
        let value = secret.expose_secret().to_owned();
        self.0.lock().unwrap().insert(id.0.clone(), value);
        Ok(())
    }

    fn delete(&self, id: &ServerId) -> Result<(), SecretError> {
        self.0.lock().unwrap().remove(&id.0);
        Ok(())
    }
}

/// Accepts [`PASSWORD`] and presents [`FINGERPRINT`].
#[derive(Default)]
pub struct FakeConnector {
    pub logins: Mutex<usize>,
    pub server: Arc<FakeServer>,
    /// The files behind the host `db.test`.
    pub db: Arc<FakeServer>,
}

impl Connector for FakeConnector {
    fn host_key(&self, _: String, _: u16) -> Pending<HostKey> {
        Box::pin(async {
            Ok(HostKey {
                algorithm: "ssh-ed25519".into(),
                fingerprint: FINGERPRINT.into(),
            })
        })
    }

    fn connect(
        &self,
        to: Target,
        _: HostKey,
        credential: Credential,
    ) -> Pending<Arc<dyn RemoteFs>> {
        *self.logins.lock().unwrap() += 1;
        let accepted = matches!(
            credential,
            Credential::Password(password) if password.expose_secret() == PASSWORD
        );
        let server = if to.host == "db.test" {
            self.db.clone()
        } else {
            self.server.clone()
        };
        Box::pin(async move {
            server.wait_if(&server.slow_login).await;
            let files = FakeFiles(server);
            if accepted {
                Ok(Arc::new(files) as Arc<dyn RemoteFs>)
            } else {
                Err(RemoteError::AuthRejected)
            }
        })
    }
}
