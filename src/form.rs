//! The one binary form of each record, change and read of the debugger: what
//! Xmip Storage keeps and what crosses to it.

use codec::cursor::Cursor;
use codec::field;
use codec::form::Form;
use codec::writer::ByteWriter;
use codec::{CodecError, Result};

use crate::{Activation, Breakpoint, Change, Read, Standing, Which, XmipPausedJourney};

fn write_flag(out: &mut Vec<u8>, flag: bool) {
    out.byte(u8::from(flag));
}

fn read_flag(cursor: &mut Cursor<'_>) -> Result<bool> {
    field::read_optional(cursor, |_| Ok(())).map(|present| present.is_some())
}

fn write_text(out: &mut Vec<u8>, value: Option<&String>) {
    field::optional(out, value, |out, value| field::text(out, value));
}

fn write_id(out: &mut Vec<u8>, id: Option<u128>) {
    field::optional(out, id, |out, id| {
        out.u128_be(id);
    });
}

impl Form for Breakpoint {
    fn write(&self, out: &mut Vec<u8>) {
        out.u128_be(self.id);
        field::text(out, &self.scope);
        write_text(out, self.expression.as_ref());
        out.u64_be(self.from_hit);
        write_flag(out, self.all);
        write_id(out, self.journey);
        field::text(out, &self.by);
        out.u64_be(self.set_unix_nanos);
        out.u64_be(self.hits);
    }

    fn read(cursor: &mut Cursor<'_>) -> Result<Self> {
        Ok(Self {
            id: cursor.u128_be()?,
            scope: field::read_text(cursor)?,
            expression: field::read_optional(cursor, field::read_text)?,
            from_hit: cursor.u64_be()?,
            all: read_flag(cursor)?,
            journey: field::read_optional(cursor, Cursor::u128_be)?,
            by: field::read_text(cursor)?,
            set_unix_nanos: cursor.u64_be()?,
            hits: cursor.u64_be()?,
        })
    }
}

impl Form for Activation {
    fn write(&self, out: &mut Vec<u8>) {
        write_flag(out, self.active);
        field::text(out, &self.by);
        out.u64_be(self.since_unix_nanos);
        out.u64_be(self.revision);
        out.u64_be(self.resumed_through);
    }

    fn read(cursor: &mut Cursor<'_>) -> Result<Self> {
        Ok(Self {
            active: read_flag(cursor)?,
            by: field::read_text(cursor)?,
            since_unix_nanos: cursor.u64_be()?,
            revision: cursor.u64_be()?,
            resumed_through: cursor.u64_be()?,
        })
    }
}

impl Form for XmipPausedJourney {
    fn write(&self, out: &mut Vec<u8>) {
        for id in [self.journey, self.breakpoint, self.message] {
            out.u128_be(id);
        }
        field::text(out, &self.node);
        field::text(out, &self.subscription);
        out.u64_be(self.place);
        out.u64_be(self.paused_unix_nanos);
        write_text(out, self.resumed_by.as_ref());
        field::counted(out, &self.kept);
    }

    fn read(cursor: &mut Cursor<'_>) -> Result<Self> {
        Ok(Self {
            journey: cursor.u128_be()?,
            breakpoint: cursor.u128_be()?,
            message: cursor.u128_be()?,
            node: field::read_text(cursor)?,
            subscription: field::read_text(cursor)?,
            place: cursor.u64_be()?,
            paused_unix_nanos: cursor.u64_be()?,
            resumed_by: field::read_optional(cursor, field::read_text)?,
            kept: field::read_counted(cursor)?.to_vec(),
        })
    }
}

impl Form for Standing {
    fn write(&self, out: &mut Vec<u8>) {
        self.activation.write(out);
        self.breakpoints.write(out);
        self.paused.write(out);
    }

    fn read(cursor: &mut Cursor<'_>) -> Result<Self> {
        Ok(Self {
            activation: Activation::read(cursor)?,
            breakpoints: Vec::read(cursor)?,
            paused: Vec::read(cursor)?,
        })
    }
}

impl Form for Read {
    fn write(&self, out: &mut Vec<u8>) {
        let (kind, journey) = match self.which {
            Which::Paused => (0, 0),
            Which::Resumed => (1, 0),
            Which::One(journey) => (2, journey),
        };
        out.byte(kind);
        out.u128_be(journey);
        out.u64_be(self.after);
        out.u32_be(self.most);
    }

    fn read(cursor: &mut Cursor<'_>) -> Result<Self> {
        let kind = cursor.byte()?;
        let journey = cursor.u128_be()?;
        Ok(Self {
            which: match kind {
                0 => Which::Paused,
                1 => Which::Resumed,
                2 => Which::One(journey),
                other => {
                    let why = format!("no read of paused Journeys is kind {other}");
                    return Err(CodecError::new(why));
                }
            },
            after: cursor.u64_be()?,
            most: cursor.u32_be()?,
        })
    }
}

impl Form for Change {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Activate { by } => {
                out.byte(0);
                field::text(out, by);
            }
            Self::Deactivate { by } => {
                out.byte(1);
                field::text(out, by);
            }
            Self::Set(breakpoint) => {
                out.byte(2);
                breakpoint.write(out);
            }
            Self::Remove { breakpoint } => {
                out.byte(3);
                out.u128_be(*breakpoint);
            }
            Self::Pause(paused) => {
                out.byte(4);
                paused.write(out);
            }
            Self::Resume { journey, by } => {
                out.byte(5);
                out.u128_be(*journey);
                field::text(out, by);
            }
            Self::Release { journey } => {
                out.byte(6);
                out.u128_be(*journey);
            }
        }
    }

    fn read(cursor: &mut Cursor<'_>) -> Result<Self> {
        Ok(match cursor.byte()? {
            0 => Self::Activate {
                by: field::read_text(cursor)?,
            },
            1 => Self::Deactivate {
                by: field::read_text(cursor)?,
            },
            2 => Self::Set(Breakpoint::read(cursor)?),
            3 => Self::Remove {
                breakpoint: cursor.u128_be()?,
            },
            4 => Self::Pause(XmipPausedJourney::read(cursor)?),
            5 => Self::Resume {
                journey: cursor.u128_be()?,
                by: field::read_text(cursor)?,
            },
            6 => Self::Release {
                journey: cursor.u128_be()?,
            },
            other => {
                let why = format!("no change of the debugger is kind {other}");
                return Err(CodecError::new(why));
            }
        })
    }
}
