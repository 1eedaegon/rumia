use crate::{ActivityRecord, Error, Result};
use futures_util::lock::Mutex;
use liveactivity::LayoutActivityRecord;

pub(crate) trait Generation {
    fn cursor(&self) -> (String, u64);
}

impl Generation for ActivityRecord {
    fn cursor(&self) -> (String, u64) {
        (self.id.clone(), self.snapshot.revision)
    }
}

impl Generation for LayoutActivityRecord {
    fn cursor(&self) -> (String, u64) {
        (self.id.clone(), self.snapshot.revision)
    }
}

#[derive(Default)]
pub(crate) struct Session(Mutex<Option<(String, u64)>>);

fn inactive() -> Error {
    Error::new("NOT_FOUND", "Start the activity first.")
}

impl Session {
    pub async fn start<T: Generation>(
        &self,
        request: impl Future<Output = Result<T>>,
    ) -> Result<T> {
        let mut active = self.0.lock().await;
        if active.is_some() {
            return Err(Error::new("CONFLICT", "This activity is already active."));
        }
        let record = request.await?;
        *active = Some(record.cursor());
        Ok(record)
    }

    pub async fn update<T: Generation, F: Future<Output = Result<T>>>(
        &self,
        request: impl FnOnce(String, u64) -> F,
    ) -> Result<T> {
        let mut active = self.0.lock().await;
        let (id, revision) = active.as_ref().ok_or_else(inactive)?;
        let next = revision
            .checked_add(1)
            .ok_or_else(|| Error::new("STALE_REVISION", "Revision limit reached."))?;
        let record = request(id.clone(), next).await?;
        *active = Some(record.cursor());
        Ok(record)
    }

    pub async fn end<T, F: Future<Output = Result<T>>>(
        &self,
        request: impl FnOnce(String) -> F,
    ) -> Result<T> {
        let mut active = self.0.lock().await;
        let (id, _) = active.as_ref().ok_or_else(inactive)?;
        let record = request(id.clone()).await?;
        *active = None;
        Ok(record)
    }
}
