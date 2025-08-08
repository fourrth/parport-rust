use std::{ffi::CString, io, path::Path};

use bitflags::bitflags;
use nix::libc::{c_int, close, open, O_RDWR};

use crate::{
    from_nix_result,
    header::{pp_claim, pp_data_direction, pp_release, pp_write_data},
};

struct Guard(pub c_int);
pub struct Context {
    fd: Guard,
}

bitflags! {
    #[derive(Debug, Clone, Copy)]
    pub struct ControlPins: u8 {
        const STROBE = crate::header::PARPORT_CONTROL_STROBE as u8;
        const LINEFEED = crate::header::PARPORT_CONTROL_AUTOFD as u8;
        const RESET = crate::header::PARPORT_CONTROL_INIT as u8;
        const SELECT_PRINTER = crate::header::PARPORT_CONTROL_SELECT as u8;
    }
    #[derive(Debug, Clone, Copy)]
    pub struct StatusPins: u8 {
        const ERROR = crate::header::PARPORT_STATUS_ERROR as u8;
        const SELECT = crate::header::PARPORT_STATUS_SELECT as u8;
        const PAPEROUT = crate::header::PARPORT_STATUS_PAPEROUT as u8;
        const ACK = crate::header::PARPORT_STATUS_ACK as u8;
        const BUSY = crate::header::PARPORT_STATUS_BUSY as u8;
    }
    #[derive(Debug, Clone, Copy)]
    pub struct DataPins: u8 {
        const DATA0 = 0x01;
        const DATA1 = 0x02;
        const DATA2 = 0x04;
        const DATA3 = 0x08;
        const DATA4 = 0x10;
        const DATA5 = 0x20;
        const DATA6 = 0x40;
        const DATA7 = 0x80;
    }
}

impl Context {
    /// Creates a new parallel port context based on given path
    pub fn new(device: &Path) -> io::Result<Self> {
        unsafe {
            let fd = open(
                CString::new(device.as_os_str().to_str().unwrap())
                    .unwrap()
                    .as_ptr(),
                O_RDWR,
            );
            pp_claim(fd)?;

            // force forward direction so we drive the port
            pp_data_direction(fd, &(0i32) as &_ as *const i32)?;

            // also write zeros because there's no reason not to...
            // also, real quick notice that mut is when
            // we modify the parallel port state. We don't really have to do this,
            // but it does make sense to do it like that
            let mut r = Self { fd: Guard(fd) };
            r.write_control(ControlPins::empty())?;
            r.write_data(DataPins::empty())?;
            Ok(r)
        }
    }
    /// Write a byte to the 8 data pins
    pub fn write_data(&mut self, data: DataPins) -> io::Result<()> {
        from_nix_result(unsafe { pp_write_data(self.fd.0, &data.bits() as &_ as *const u8) })
    }
    /// Write out to the 4 control pins
    /// Note that setting all to logic high,
    /// will result in all high electrically in the output,
    /// so no weird logic flips/inversions are required
    /// (for example, pin 17 which is Select-Printer)
    pub fn write_control(&mut self, data: ControlPins) -> io::Result<()> {
        const INVERT_MASK: ControlPins = ControlPins::STROBE
            .union(ControlPins::LINEFEED)
            .union(ControlPins::SELECT_PRINTER);
        from_nix_result(unsafe {
            pp_write_data(self.fd.0, &(data ^ INVERT_MASK).bits() as &_ as *const u8)
        })
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        unsafe {
            let q = from_nix_result(pp_release(self.0));
            close(self.0);
            // just so we know what happened, though
            // i really doubt this is necessary
            q.unwrap();
        }
    }
}
