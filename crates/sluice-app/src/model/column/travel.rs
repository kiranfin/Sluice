//! The way back and forward through the folders a column has shown.

use gpui_kit::{Context, Pixels, point};
use sluice_core::{Entry, History, Way};

use super::{
    super::place::{Listing, Place},
    Column, ColumnEvent,
};
use crate::model::Pick;

/// A folder the column has shown, and where the list stood in it.
#[derive(Debug, Clone)]
pub struct Step {
    place: Place,
    cursor: Option<String>,
    offset: Pixels,
}

/// Where a column was before a drag opened folders in it.
#[derive(Debug, Clone)]
pub struct Origin {
    step: Step,
    history: History<Step>,
}

/// Why a folder is read, which says what its arrival does to the way.
pub(super) enum Arrival {
    /// Somebody asked for it; the name is selected if there is one.
    Visit(Option<String>),
    /// This many steps along the way.
    Travel(Way, usize),
    /// A drag that began in this folder hovers over it. Nothing is said if it fails.
    Spring(Place),
    /// The drag was given up.
    Return(Step),
}

impl Column {
    /// Goes back or forward. Without a way back, Back goes to the folder above.
    pub fn travel(&mut self, way: Way, cx: &mut Context<Self>) {
        if self.place.is_none() {
            return;
        }
        // Pressed again before the folder is there, it goes one step further.
        let pressed = match self.travelling {
            Some((going, steps)) if going == way => steps + 1,
            _ => 1,
        };
        let Some((steps, next)) = self.history.ahead(way, pressed) else {
            if way == Way::Back {
                self.retreat(cx);
            }
            return;
        };
        let place = next.place.clone();
        self.visit(place, Arrival::Travel(way, steps), cx);
        self.travelling = Some((way, steps));
    }

    /// The folder above, for Back at the start of the way. Forward leads down again.
    fn retreat(&mut self, cx: &mut Context<Self>) {
        let parent = self.place.as_ref().and_then(Place::parent);
        if let (Some(parent), Some(left)) = (parent, self.step_here()) {
            self.history.retreat(left);
            self.typed += 1;
            self.settle_on(parent, Listing::Loading, Vec::new(), cx);
            self.fetch(cx);
        }
    }

    /// What there is to come back to after a drag has opened folders here.
    #[must_use]
    pub fn origin(&self) -> Option<Origin> {
        Some(Origin {
            step: self.step_here()?,
            history: self.history.clone(),
        })
    }

    /// Opens a folder that a drag hovers over. The way only notes where the drag began.
    pub fn spring(&mut self, place: Place, origin: &Origin, cx: &mut Context<Self>) {
        let from = origin.step.place.clone();
        self.visit(place, Arrival::Spring(from), cx);
    }

    /// Goes back to where a drag began, as if it had not opened anything.
    pub fn restore(&mut self, origin: Origin, cx: &mut Context<Self>) {
        self.history = origin.history;
        if self.place.as_ref() == Some(&origin.step.place) {
            // Nothing that is still being read may move the list away.
            self.typed += 1;
        } else {
            let place = origin.step.place.clone();
            self.visit(place, Arrival::Return(origin.step), cx);
        }
    }

    /// Drops the way, whose folders belong to a server that is left.
    pub fn forget_way(&mut self) {
        self.history = History::default();
    }

    fn step_here(&self) -> Option<Step> {
        Some(Step {
            place: self.place.clone()?,
            cursor: self.cursor().map(str::to_owned),
            offset: self.scroll.0.borrow().base_handle.offset().y,
        })
    }

    /// Notes the folder on screen before `next` takes its place.
    pub(super) fn record(&mut self, next: &Place) {
        let Some(left) = self.step_here() else {
            return;
        };
        let noted = self.history.ahead(Way::Back, 1);
        let noted = noted.is_some_and(|(_, last)| last.place == left.place);
        if left.place != *next && !noted && self.listing != Listing::Missing {
            self.history.visit(left);
        }
    }

    /// Shows a folder that has been read.
    pub(super) fn arrive(
        &mut self,
        place: Place,
        entries: Vec<Entry>,
        how: Arrival,
        cx: &mut Context<Self>,
    ) {
        let step = match &how {
            Arrival::Travel(way, steps) => {
                let step = self.history.ahead(*way, *steps);
                let step = step.map(|(_, step)| step.clone());
                if let Some(left) = self.step_here() {
                    self.history.go(*way, *steps, left);
                }
                step
            }
            Arrival::Return(step) => Some(step.clone()),
            Arrival::Spring(from) => {
                if self.place.as_ref() == Some(from) {
                    self.record(&place);
                }
                None
            }
            Arrival::Visit(_) => {
                self.record(&place);
                None
            }
        };
        // What is still being read of the folder before is of no use any more.
        self.request += 1;
        self.settle_on(place, Listing::Ready, entries, cx);
        if let Some(step) = step {
            self.stand_at(step, cx);
        }
        if let Arrival::Visit(Some(name)) = how {
            self.reveal_or_tell(name, cx);
        }
    }

    /// Puts the list where it was when its folder was left.
    fn stand_at(&mut self, step: Step, cx: &mut Context<Self>) {
        if let Some(name) = step.cursor
            && self.shown.iter().any(|entry| entry.name == name)
        {
            self.pick(&name, Pick::Only, cx);
        }
        let mut scroll = self.scroll.0.borrow_mut();
        scroll.deferred_scroll_to_item = None;
        let across = scroll.base_handle.offset().x;
        scroll.base_handle.set_offset(point(across, step.offset));
    }

    /// Says that a folder cannot be opened. One that is gone leaves the way.
    pub(super) fn unopened(
        &mut self,
        place: Place,
        listing: Listing,
        how: Arrival,
        cx: &mut Context<Self>,
    ) {
        self.travelling = None;
        if matches!(how, Arrival::Spring(_) | Arrival::Return(_)) {
            return;
        }
        if let (Arrival::Travel(way, steps), Listing::Missing) = (how, &listing) {
            let here = self.place.as_ref();
            self.history
                .forget(way, steps, |step| Some(&step.place) == here);
        }
        let reason = match listing {
            Listing::Failed(reason) | Listing::Lost(reason) => Some(reason),
            _ => None,
        };
        cx.emit(ColumnEvent::Unopened { place, reason });
    }
}
