use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::guest::Guest;
use crate::guest_state::GuestState;
use crate::held_slot::HeldSlot;
use crate::room_error::RoomError;
use rollive_setup::{GUEST_SLOTS, RoomSettings};

/// Who is waiting and who is in the studio; pure state, no networking.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Room {
    pub settings: RoomSettings,
    pub guests: Vec<Guest>,
    #[serde(skip)]
    #[cfg_attr(feature = "ts", ts(skip))]
    held: Vec<HeldSlot>,
}

/// How long a dropped guest's slot waits for them: a reload or a brief network cut.
pub const RECONNECT_GRACE: Duration = Duration::from_secs(120);

impl Room {
    pub fn new(settings: RoomSettings) -> Self {
        Self {
            settings,
            ..Self::default()
        }
    }

    pub fn join(&mut self, name: &str, agent: &str, audio_only: bool) -> Result<Guest, RoomError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(RoomError::NameRequired);
        }
        if audio_only && !self.settings.allow_audio_only {
            return Err(RoomError::AudioOnlyNotAllowed);
        }
        let (state, slot) = if self.settings.waiting_room {
            (GuestState::Waiting, None)
        } else {
            (GuestState::Admitted, Some(self.free_slot()?))
        };
        let guest = Guest {
            id: Uuid::new_v4(),
            name: name.to_string(),
            agent: agent.to_string(),
            audio_only,
            state,
            slot,
        };
        self.guests.push(guest.clone());
        Ok(guest)
    }

    /// Puts a returning guest straight back into the slot held for `token`, if still held.
    pub fn rejoin(
        &mut self,
        token: &str,
        name: &str,
        agent: &str,
        audio_only: bool,
        now: Instant,
    ) -> Option<Guest> {
        self.held.retain(|h| h.until > now);
        let index = self.held.iter().position(|h| h.token == token)?;
        let slot = self.held.remove(index).slot;
        if self.in_slot(slot).is_some() {
            return None;
        }
        let guest = Guest {
            id: Uuid::new_v4(),
            name: name.trim().to_string(),
            agent: agent.to_string(),
            audio_only,
            state: GuestState::Admitted,
            slot: Some(slot),
        };
        self.guests.push(guest.clone());
        Some(guest)
    }

    /// A guest's connection ended; an admitted one keeps its slot for `token` a while.
    pub fn leave(&mut self, id: Uuid, token: Option<&str>, now: Instant) -> Result<(), RoomError> {
        let guest = self.remove(id)?;
        if let (Some(slot), Some(token)) = (guest.slot, token) {
            self.held.push(HeldSlot {
                token: token.to_string(),
                slot,
                until: now + RECONNECT_GRACE,
            });
        }
        Ok(())
    }

    pub fn admit(&mut self, id: Uuid) -> Result<(), RoomError> {
        let slot = self.free_slot()?;
        let guest = self
            .guests
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or(RoomError::UnknownGuest)?;
        if guest.state != GuestState::Admitted {
            guest.state = GuestState::Admitted;
            guest.slot = Some(slot);
        }
        Ok(())
    }

    /// Rejecting a waiting guest and removing an admitted one are the same operation.
    pub fn remove(&mut self, id: Uuid) -> Result<Guest, RoomError> {
        let index = self
            .guests
            .iter()
            .position(|g| g.id == id)
            .ok_or(RoomError::UnknownGuest)?;
        Ok(self.guests.remove(index))
    }

    pub fn admitted(&self) -> impl Iterator<Item = &Guest> {
        self.guests
            .iter()
            .filter(|g| g.state == GuestState::Admitted)
    }

    /// The admitted guest holding a 1-based slot.
    pub fn in_slot(&self, slot: u8) -> Option<&Guest> {
        self.admitted().find(|g| g.slot == Some(slot))
    }

    /// Lowest slot nobody holds or is coming back to, so the first guest admitted always lands
    /// in slot 1.
    fn free_slot(&self) -> Result<u8, RoomError> {
        let now = Instant::now();
        let held = |slot: u8| self.held.iter().any(|h| h.slot == slot && h.until > now);
        (1u8..)
            .take(GUEST_SLOTS)
            .find(|slot| self.in_slot(*slot).is_none() && !held(*slot))
            .ok_or(RoomError::Full)
    }
}
