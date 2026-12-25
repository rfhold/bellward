use crate::{Done, Minds, tame};
use std::fs;

impl Minds<'_> {
    /// What `remove` would take away, by name.
    pub fn goes(&self, name: &str) -> Done {
        let state = self.store.load()?;
        let one = state
            .minds
            .get(name)
            .ok_or_else(|| format!("There is no {}.", tame(name)))?;
        let id = |id: &Option<String>| id.clone().unwrap_or("none".into());
        Ok(format!(
            "This goes for good:\n  watch   {}\n  mind    {}\n  warden  {}\n  folder  {}",
            id(&one.watch),
            id(&one.mind),
            id(&one.warden),
            self.store.of(name).display()
        ))
    }

    /// Stops at the first failure and keeps its notes, so that a second run
    /// finishes the work.
    pub fn remove(&self, name: &str) -> Done {
        let mut state = self.store.load()?;
        // The last cost still belongs to today.
        self.count(&mut state);
        self.store.save(&state)?;
        let one = state
            .minds
            .get(name)
            .cloned()
            .ok_or_else(|| format!("There is no {}.", tame(name)))?;
        if let Some(id) = &one.watch {
            self.delete(&format!("/api/experimental/automation/{id}"))?;
        }
        for id in [&one.warden, &one.mind].into_iter().flatten() {
            self.delete_session(id)?;
            state.seen.remove(id);
        }
        let folder = self.store.of(name);
        let gone = match fs::symlink_metadata(&folder) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
            Ok(m) if !m.is_dir() => return Err(format!("{} is no folder.", folder.display())),
            Ok(_) => fs::remove_dir_all(&folder),
        };
        gone.map_err(|e| format!("{}: {e}", folder.display()))?;
        state.minds.remove(name);
        self.store.save(&state)?;
        Ok(format!("{name} is removed."))
    }

    /// With all automations it holds; a watch would only pause itself.
    pub(crate) fn delete_session(&self, id: &str) -> Done<()> {
        match self.owned(id) {
            Ok(all) => {
                for info in all {
                    let id = crate::add::id_of(&info)?;
                    self.delete(&format!("/api/experimental/automation/{id}"))?;
                }
            }
            Err(crate::Fault::Missing) => {}
            Err(e) => return Err(e.into()),
        }
        self.delete(&format!("/api/session/{id}")).map(|_| ())
    }
}
