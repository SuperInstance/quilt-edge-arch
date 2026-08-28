//! The 5+1 opcodes. Same as everywhere else; this is the polyformalism promise.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Opcode {
    /// Bind a cell to a value
    Bind,
    /// Link two cells
    Link,
    /// Apply an effect to a cell
    Effect,
    /// View a cell's state (read-only)
    View,
    /// Advance the cell's TICK
    Tick,
    /// Forget a cell's state (the +1)
    Forget,
}

impl Opcode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Bind => "BIND",
            Self::Link => "LINK",
            Self::Effect => "EFFECT",
            Self::View => "VIEW",
            Self::Tick => "TICK",
            Self::Forget => "FORGET",
        }
    }
}

pub type OpCode = Opcode;
