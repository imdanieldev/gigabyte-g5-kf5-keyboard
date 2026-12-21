use gigabyte_rgb_studio::device::AcpiDevice;

fn main() {
    match AcpiDevice::open() {
        Ok(device) => {
            println!("Connected: {}", device.path());
            match device.read_keyboard_state() {
                Ok(state) => println!("{state:#?}"),
                Err(error) => eprintln!("Read failed: {error}"),
            }
            match device.read_capabilities() {
                Ok(capabilities) => println!("Capabilities: {capabilities:?}"),
                Err(error) => eprintln!("Capability read failed: {error}"),
            }
        }
        Err(error) => {
            eprintln!("Could not connect: {error}");
            std::process::exit(1);
        }
    }
}
