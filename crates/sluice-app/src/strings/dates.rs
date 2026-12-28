//! The words of dates.

use super::Text;

/// Date of today.
pub const TODAY: Text = Text::new("Heute", "Today");
/// Date of yesterday.
pub const YESTERDAY: Text = Text::new("Gestern", "Yesterday");

/// Short month names, January first. German ones carry their full stop.
pub const MONTHS_SHORT: [Text; 12] = [
    Text::new("Jan.", "Jan"),
    Text::new("Feb.", "Feb"),
    Text::new("März", "Mar"),
    Text::new("Apr.", "Apr"),
    Text::new("Mai", "May"),
    Text::new("Juni", "Jun"),
    Text::new("Juli", "Jul"),
    Text::new("Aug.", "Aug"),
    Text::new("Sep.", "Sep"),
    Text::new("Okt.", "Oct"),
    Text::new("Nov.", "Nov"),
    Text::new("Dez.", "Dec"),
];

/// Month names, January first.
pub const MONTHS: [Text; 12] = [
    Text::new("Januar", "January"),
    Text::new("Februar", "February"),
    Text::new("März", "March"),
    Text::new("April", "April"),
    Text::new("Mai", "May"),
    Text::new("Juni", "June"),
    Text::new("Juli", "July"),
    Text::new("August", "August"),
    Text::new("September", "September"),
    Text::new("Oktober", "October"),
    Text::new("November", "November"),
    Text::new("Dezember", "December"),
];
