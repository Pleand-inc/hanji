use std::io;

use hanji_system::{Awaited, Source, Wakes};
use windows::Networking::Connectivity::{NetworkInformation, NetworkStatusChangedEventHandler};

#[derive(Debug)]
pub struct NetworkWatch {
    changes: Wakes,
    handler: Option<i64>,
}

impl NetworkWatch {
    pub fn begin() -> io::Result<Self> {
        let (changes, waker) = Wakes::pair()?;
        let handler = NetworkStatusChangedEventHandler::new(move |_| {
            waker
                .another()
                .and_then(|mut waker| waker.wake())
                .unwrap_or_else(drop);
            Ok(())
        });
        Ok(Self {
            changes,
            handler: Some(NetworkInformation::NetworkStatusChanged(&handler)?),
        })
    }

    #[must_use]
    pub fn over(changes: Wakes) -> Self {
        Self {
            changes,
            handler: None,
        }
    }

    pub fn has_changed(&mut self) -> io::Result<bool> {
        Ok(self.changes.took_a_wake()?)
    }
}

impl Drop for NetworkWatch {
    fn drop(&mut self) {
        if let Some(handler) = self.handler {
            NetworkInformation::RemoveNetworkStatusChanged(handler).unwrap_or_else(drop);
        }
    }
}

impl Awaited for NetworkWatch {
    fn source(&self) -> Source {
        self.changes.source()
    }
}
