#![no_std]
#![no_main]

use cortex_m_rt::entry;
use nrf52833_pac::Peripherals;
use panic_halt as _;

#[entry]
fn main() -> ! {
    let p = unsafe { Peripherals::steal() };

    // turn LEDs on

    let mut b = false;
    for (port, pin) in ROWS {
        configure_pin(&p, port, pin, b);
        b ^= true;
    }

    for (port, pin) in COLS {
        configure_pin(&p, port, pin, b);
        b ^= true;
    }

    loop {}
}

const ROWS: [(u32, u32); 5] = [(0, 21), (0, 22), (0, 15), (0, 24), (0, 19)];

const COLS: [(u32, u32); 5] = [(0, 28), (0, 11), (0, 31), (1, 05), (0, 30)];

fn configure_pin(p: &Peripherals, port: u32, pin: u32, initial_state: bool) {
    assert!(port < 2);
    assert!(pin < 32);

    let port = match port {
        0 => &*p.p0,
        1 => &*p.p1,
        _ => unreachable!(),
    };

    let bit = 1 << pin;
    match initial_state {
        true => port.outset().write(|w| unsafe { w.bits(bit) }),
        false => port.outclr().write(|w| unsafe { w.bits(bit) }),
    };

    port.pin_cnf(pin as usize).write(|w| w.dir().output());
}
