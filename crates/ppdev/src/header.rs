#![allow(unused)]
//! This module is the ppdev.h header, along with
//!  and select parts of the parport.h header

// Anything commented out with //*
// is obsolete (done with IO_OBSOLETE)and is almost certainly not implemented
// in the actual driver code (ppdev.c)
// Everything here was done in accordance to how the actual driver
// uses it, not the header

use nix::{
    ioctl_none, ioctl_read, ioctl_write_int, ioctl_write_ptr,
    libc::{self, c_int, c_uint},
};
// Here is also the names that wikipedia says for each:

/// Strobe
pub const PARPORT_CONTROL_STROBE: c_int = 0x1;
/// Linefeed
pub const PARPORT_CONTROL_AUTOFD: c_int = 0x2;
/// Reset
pub const PARPORT_CONTROL_INIT: c_int = 0x4;
/// Select-Printer
pub const PARPORT_CONTROL_SELECT: c_int = 0x8;

/// Error
pub const PARPORT_STATUS_ERROR: c_int = 0x8;
/// Select
pub const PARPORT_STATUS_SELECT: c_int = 0x10;
/// Paper-Out
pub const PARPORT_STATUS_PAPEROUT: c_int = 0x20;
/// Ack
pub const PARPORT_STATUS_ACK: c_int = 0x40;
/// Busy
pub const PARPORT_STATUS_BUSY: c_int = 0x80;

/* The "modes" entry in parport is a bit field representing the
capabilities of the hardware. */
pub const PARPORT_MODE_PCSPP: c_int = (1 << 0); /* IBM PC registers available. */
pub const PARPORT_MODE_TRISTATE: c_int = (1 << 1); /* Can tristate. */
pub const PARPORT_MODE_EPP: c_int = (1 << 2); /* Hardware EPP. */
pub const PARPORT_MODE_ECP: c_int = (1 << 3); /* Hardware ECP. */
pub const PARPORT_MODE_COMPAT: c_int = (1 << 4); /* Hardware 'printer protocol'. */
pub const PARPORT_MODE_DMA: c_int = (1 << 5); /* Hardware can DMA. */
pub const PARPORT_MODE_SAFEININT: c_int = (1 << 6); /* SPP registers accessible in IRQ. */

/* IEEE1284 modes:
Nibble mode, byte mode, ECP, ECPRLE and EPP are their own
'extensibility request' values.  Others are special.
'Real' ECP modes must have the IEEE1284_MODE_ECP bit set.  */
pub const IEEE1284_MODE_NIBBLE: c_int = 0;
pub const IEEE1284_MODE_BYTE: c_int = (1 << 0);
pub const IEEE1284_MODE_COMPAT: c_int = (1 << 8);
pub const IEEE1284_MODE_BECP: c_int = (1 << 9); /* Bounded ECP mode */
pub const IEEE1284_MODE_ECP: c_int = (1 << 4);
pub const IEEE1284_MODE_ECPRLE: c_int = (IEEE1284_MODE_ECP | (1 << 5));
pub const IEEE1284_MODE_ECPSWE: c_int = (1 << 10); /* Software-emulated */
pub const IEEE1284_MODE_EPP: c_int = (1 << 6);
pub const IEEE1284_MODE_EPPSL: c_int = (1 << 11); /* EPP 1.7 */
pub const IEEE1284_MODE_EPPSWE: c_int = (1 << 12); /* Software-emulated */
pub const IEEE1284_DEVICEID: c_int = (1 << 2); /* This is a flag */
pub const IEEE1284_EXT_LINK: c_int = (1 << 14); /* This flag causes the
                                                 * extensibility link to
                                                 * be requested, using
                                                 * bits 0-6. */

/* For the benefit of parport_read/write, you can use these with
 * parport_negotiate to use address operations.  They have no effect
 * other than to make parport_read/write use address transfers. */
pub const IEEE1284_ADDR: c_int = (1 << 13); /* This is a flag */
pub const IEEE1284_DATA:c_int =			 0	/* So is this */;

/* Flags for block transfer operations. */
pub const PARPORT_EPP_FAST: c_int = (1 << 0); /* Unreliable counts. */
pub const PARPORT_W91284PIC: c_int = (1 << 1); /* have a Warp9 w91284pic in the device */
pub const PARPORT_EPP_FAST_32: c_int = PARPORT_EPP_FAST; /* 32-bit EPP transfers */
pub const PARPORT_EPP_FAST_16: c_int = (1 << 2); /* 16-bit EPP transfers */
pub const PARPORT_EPP_FAST_8: c_int = (1 << 3); /* 8-bit EPP transfers */

pub const PP_IOCTL: u8 = b'p';

/* Set mode for read/write (e.g. IEEE1284_MODE_EPP) */
ioctl_write_ptr!(pp_set_mode, PP_IOCTL, 0x80, c_int);

/* Read status */
ioctl_read!(pp_read_status, PP_IOCTL, 0x81, u8);
//* ioctl_write_ptr!(pp_write_status, PP_IOCTL, 0x82, u8);

/* Read/write control */
ioctl_read!(pp_read_control, PP_IOCTL, 0x83, u8);
ioctl_write_ptr!(pp_write_control, PP_IOCTL, 0x84, u8);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frob {
    mask: u8,
    val: u8,
}
ioctl_write_ptr!(pp_frob_control, PP_IOCTL, 0x8e, Frob);

/* Read/write data */
ioctl_read!(pp_read_data, PP_IOCTL, 0x85, u8);
ioctl_write_ptr!(pp_write_data, PP_IOCTL, 0x86, u8);

/* Read/write econtrol (not used) */
// ioctl_read!(pp_read_econtrol, PP_IOCTL, 0x87, u8);
// ioctl_write_ptr!(pp_write_econtrol, PP_IOCTL, 0x88, u8);

/* Read/write FIFO (not used) */
// ioctl_read!(pp_read_fifo, PP_IOCTL, 0x89, u8);
// ioctl_write_ptr!(pp_write_fifo, PP_IOCTL, 0x8a, u8);

/* Claim the port to start using it */
ioctl_none!(pp_claim, PP_IOCTL, 0x8b);

/* Release the port when you aren't using it */
ioctl_none!(pp_release, PP_IOCTL, 0x8c);

/* Yield the port (release it if another driver is waiting,
 * then reclaim) */
ioctl_none!(pp_yield, PP_IOCTL, 0x8d);

/* Register device exclusively (must be before PPCLAIM). */
ioctl_none!(pp_exclusive, PP_IOCTL, 0x8f);

/* Data line direction: non-zero for input mode. */
ioctl_write_ptr!(pp_data_direction, PP_IOCTL, 0x90, c_int);

/* Negotiate a particular IEEE 1284 mode. */
ioctl_write_ptr!(pp_negotiate, PP_IOCTL, 0x91, c_int);

/* Set control lines when an interrupt occurs. */
ioctl_write_ptr!(pp_write_control_on_irq, PP_IOCTL, 0x92, u8);

/* Clear (and return) interrupt count. */
ioctl_read!(pp_clear_irq, PP_IOCTL, 0x93, c_int);

/* Set the IEEE 1284 phase that we're in (e.g. IEEE1284_PH_FWD_IDLE) */
ioctl_write_ptr!(pp_set_phase, PP_IOCTL, 0x94, c_int);

/* Set and get port timeout (struct timeval's) */
ioctl_read!(pp_get_time, PP_IOCTL, 0x95, libc::timeval);
ioctl_write_ptr!(pp_set_time, PP_IOCTL, 0x96, libc::timeval);

/* Get available modes (what the hardware can do) */
ioctl_read!(pp_get_modes, PP_IOCTL, 0x97, c_uint);

/* Get the current mode and phaze */
ioctl_read!(pp_get_mode, PP_IOCTL, 0x98, c_int);
ioctl_read!(pp_get_phase, PP_IOCTL, 0x99, c_int);

/* get/set flags */

ioctl_read!(pp_get_flags, PP_IOCTL, 0x9a, c_int);
// Interesting note, the driver will ignore/clear any other
// bits outside of the PP_FLAGMASK, so you don't have
// to worry about them
ioctl_write_ptr!(pp_set_flags, PP_IOCTL, 0x9b, c_int);

/* flags visible to the world */
pub const PP_FASTWRITE: c_int = 1 << 2;
pub const PP_FASTREAD: c_int = 1 << 3;
pub const PP_W91284PIC: c_int = 1 << 4;

/* only masks user-visible flags */
pub const PP_FLAGMASK: c_int = PP_FASTWRITE | PP_FASTREAD | PP_W91284PIC;
