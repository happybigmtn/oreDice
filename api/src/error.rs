use steel::*;

#[repr(u32)]
#[derive(Clone, Copy, Debug)]
pub enum OreDiceError {
    NotAuthorized = 1,
}

error!(OreDiceError);

