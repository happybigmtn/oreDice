use steel::*;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct PlaceholderEvent {
    pub disc: u64,
}

event!(PlaceholderEvent);

