use crate::{
    engine::{Event, USB},
    midi::{clear_output, output, receive},
    wire::{self, Decoder},
};
#[cfg(not(test))]
use stm32h7xx_hal::usb_hs::{UsbBus, USB2};
use usb_device::{class_prelude::*, prelude::*};

#[cfg(test)]
type Bus = crate::Bus;
#[cfg(not(test))]
type Bus = UsbBus<USB2>;
pub type Link = (UsbDevice<'static, Bus>, Port);
pub struct Port {
    control: InterfaceNumber,
    stream: InterfaceNumber,
    rx: EndpointOut<'static, Bus>,
    tx: EndpointIn<'static, Bus>,
    alt: u8,
    decoder: Decoder,
    pending: Option<Event>,
}
impl Port {
    fn clear(&mut self) {
        self.decoder = Decoder::default();
        self.pending = None;
        clear_output();
        receive(USB, Event(255, 0, 0));
    }
}
impl UsbClass<Bus> for Port {
    fn get_configuration_descriptors(&self, w: &mut DescriptorWriter) -> usb_device::Result<()> {
        w.interface(self.control, 1, 1, 0)?;
        w.write(0x24, &[1, 0, 1, 9, 0, 1, self.stream.into()])?;
        w.interface(self.stream, 1, 3, 0)?;
        w.write(0x24, &[1, 0, 1, 65, 0])?;
        w.write(0x24, &[2, 1, 1, 0])?;
        w.write(0x24, &[2, 2, 2, 0])?;
        w.write(0x24, &[3, 1, 3, 1, 2, 1, 0])?;
        w.write(0x24, &[3, 2, 4, 1, 1, 1, 0])?;
        let ext = |b: &mut [u8]| {
            b[..2].fill(0);
            Ok(2)
        };
        w.endpoint_ex(&self.rx, ext)?;
        w.write(0x25, &[1, 1, 1])?;
        w.endpoint_ex(&self.tx, ext)?;
        w.write(0x25, &[1, 1, 3])?;
        w.interface_alt(self.stream, 1, 1, 3, 0, None)?;
        w.write(0x24, &[1, 0, 2, 7, 0])?;
        w.endpoint(&self.rx)?;
        w.write(0x25, &[2, 1, 1])?;
        w.endpoint(&self.tx)?;
        w.write(0x25, &[2, 1, 1])
    }
    fn control_in(&mut self, x: ControlIn<Bus>) {
        let r = x.request();
        if r.request_type == control::RequestType::Standard
            && r.recipient == control::Recipient::Interface
            && r.request == 6
            && r.index == u8::from(self.stream) as u16
            && r.value == 0x2601
        {
            x.accept_with(&wire::GTB).ok();
        }
    }
    fn reset(&mut self) {
        self.alt = 0;
        self.clear();
    }
    fn get_alt_setting(&mut self, i: InterfaceNumber) -> Option<u8> {
        if i == self.stream {
            Some(self.alt)
        } else if i == self.control {
            Some(0)
        } else {
            None
        }
    }
    fn set_alt_setting(&mut self, i: InterfaceNumber, a: u8) -> bool {
        if i == self.stream && a < 2 {
            self.clear();
            self.alt = a;
            true
        } else {
            i == self.control && a == 0
        }
    }
    fn endpoint_out(&mut self, addr: EndpointAddress) {
        if addr != self.rx.address() {
            return;
        }
        let mut buf = [0; 64];
        if let Ok(n) = self.rx.read(&mut buf) {
            for word in buf[..n].chunks_exact(4) {
                if let Some(e) = self.decoder.word(word.try_into().unwrap(), self.alt == 1) {
                    receive(USB, e);
                }
            }
        }
    }
}
#[cfg(not(test))]
pub fn init(usb: USB2) -> Link {
    let ram = cortex_m::singleton!(: [u32;1024]=[0;1024]).unwrap();
    let allocator = UsbBus::new(usb, ram);
    let bus = cortex_m::singleton!(:UsbBusAllocator<Bus>=allocator).unwrap();
    connect(bus)
}
pub fn connect(bus: &'static UsbBusAllocator<Bus>) -> Link {
    let port = Port {
        control: bus.interface(),
        stream: bus.interface(),
        rx: bus.bulk(64),
        tx: bus.bulk(64),
        alt: 0,
        pending: None,
        decoder: Decoder::default(),
    };
    // Development IDs only. Replace with assigned values before distribution.
    let mut d = UsbDeviceBuilder::new(bus, UsbVidPid(0x16c0, 0x05e4))
        .strings(&[StringDescriptors::default().product("Keyboard Keyboard V2")])
        .unwrap()
        .self_powered(true)
        .max_power(500)
        .unwrap()
        .build();
    d.set_self_powered(true);
    (d, port)
}
pub fn service((dev, port): &mut Link) {
    let was_configured = dev.state() == UsbDeviceState::Configured;
    dev.poll(&mut [port]);
    if dev.state() != UsbDeviceState::Configured {
        if was_configured {
            port.clear();
        }
        clear_output();
        port.pending = None;
        return;
    }
    if let Some((id, reply)) = port.decoder.notification() {
        if port.tx.write(&reply).is_ok() {
            port.decoder.sent(id);
        }
        return;
    }
    if port.pending.is_none() {
        port.pending = output();
    }
    if let Some(e) = port.pending {
        let (b, n) = wire::encode(e, port.alt == 1);
        if port.tx.write(&b[..n]).is_ok() {
            port.pending = None;
        }
    }
}
