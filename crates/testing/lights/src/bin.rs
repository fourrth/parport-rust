use std::{path::Path, thread::sleep, time::Duration};

use ppdev::basic::{Context, DataPins};

const BIT_ARRAY: [u8; 8] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80];

fn main() -> std::io::Result<()> {
    let mut context = Context::new(Path::new("/dev/parport0"))?;
    // It implements the iter (at least for this version of Bitflags,
    // so that is it the order of which they are defined in the bitflags struct,
    // so this should go in the order Data0,Data1,..., Data7)
    // for p in DataPins::all() {
    //     println!("{}", p.bits());
    // }

    // however, bitflags has some weird stuff missing, (like i can't cycle on that iterator)
    // so we do things differently than that

    for b in BIT_ARRAY.into_iter().cycle() {
        context.write_data(DataPins::from_bits(b).unwrap())?;
        sleep(Duration::from_millis(250));
    }

    Ok(())
}
