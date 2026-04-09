use tudelft_nes_ppu::Buttons;

/*
    A       X
    B       Z
    Select  LShift
    Start   Enter
    Up      W (Up-Arrow)
    Down    S (Down-Arrow)
    Left    A (Left-Arrow)
    Right   D (Right-Arrow)
*/

pub struct StandardController {
    /// Stores the inputs, 1 for a pressed button
    inputs_mapped: u8,

    /// When `strobe` is 1 the NES polls the controller inputs
    strobe: u8,
}

impl Default for StandardController {
    fn default() -> Self {
        Self::new()
    }
}

impl StandardController {
    pub fn new() -> Self {
        StandardController {
            inputs_mapped: 0,
            strobe: 0,
        }
    }

    /// Stores the Buttons struct into the u8 `inputs_mapped`
    pub fn set_inputs(&mut self, buttons: Buttons) {
        self.inputs_mapped = 0;
        for i in 0..=7 {
            self.inputs_mapped |= (buttons.get_by_index(i) as u8) << i;
        }
    }

    /// Writing 1 to 0x4015 sets the strobe to high, meaning we start to poll the controller
    /// Writing 0 to 0x4015 results in every read from 0x4015 to return the next button
    pub fn write(&mut self, data: u8) {
        match data & 0x01 {
            0 => self.strobe = 0,
            1 => {
                self.strobe = 1;

                // Calling read to reset the counter
                self.read();
            }
            _ => (),
        }
    }

    /// Read always returns one bit, 1 (0x41) if the button is pressed and 0 (0x40) if not.
    /// To read all buttons, the game needs to call read 8 times. To start polling the controller the game writes 1 to 0x4016, and to stop
    /// polling the game writes 0 to 0x4016
    pub fn read(&self) -> u8 {
        static mut COUNTER: u8 = 0;

        unsafe {
            if COUNTER > 7 && self.strobe == 0 {
                return 1;
            }

            let retval;
            if self.strobe == 1 {
                COUNTER = 0;
                // While polling the controller always return the state of the A button
                retval = (self.inputs_mapped & 0x1) | 0x40;
            } else {
                retval = ((self.inputs_mapped >> COUNTER) & 0x01) | 0x40; // | 0x40 because the top 5 bytes are not driven and retain the previous byte,
                                                                          // which should be 0x40
                                                                          // (some games need this behaviour since they check for 0x41 or 0x40 instead of 1 or 0)
                COUNTER += 1;
            }

            retval
        }
    }
}

#[cfg(test)]
mod controller_tests {
    use super::*;
    use serial_test::serial;
    use yare::parameterized;

    #[parameterized(
        all_pressed      =   {Buttons { a: true, b: true, select: true, start: true, up: true, down: true, left: true, right: true }, 0b11111111},
        none_pressed     =   {Buttons { a: false, b: false, select: false, start: false, up: false, down: false, left: false, right: false}, 0b00000000},
        some_pressed     =   {Buttons { a: false, b: true, select: false, start: true, up: false, down: false, left: false, right: true}, 0b10001010},
    )]
    #[serial]
    fn test_set_inputs(buttons: Buttons, expected: u8) {
        let mut controller = StandardController::new();
        controller.set_inputs(buttons);

        assert_eq!(controller.inputs_mapped, expected);
    }

    #[parameterized(
        all_pressed      =   {Buttons { a: true, b: true, select: true, start: true, up: true, down: true, left: true, right: true }, [0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41]},
        none_pressed     =   {Buttons { a: false, b: false, select: false, start: false, up: false, down: false, left: false, right: false}, [0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40]},
        some_pressed     =   {Buttons { a: false, b: true, select: false, start: true, up: false, down: false, left: false, right: true}, [0x40, 0x41, 0x40, 0x41, 0x40, 0x40, 0x40, 0x41]},
    )]
    #[serial]
    fn test_read_all_buttons(buttons: Buttons, expected: [u8; 8]) {
        let mut controller = StandardController::new();
        controller.set_inputs(buttons);

        controller.write(1);
        controller.write(0);

        for i in 0..=7 {
            assert_eq!(controller.read(), expected[i]);
        }
    }

    #[test]
    #[serial]
    fn test_read_strobe_is_1() {
        let mut controller = StandardController::new();
        controller.set_inputs(Buttons {
            a: true,
            b: false,
            select: false,
            start: true,
            up: false,
            down: false,
            left: false,
            right: true,
        });

        controller.write(1);

        for _i in 0..=7 {
            assert_eq!(controller.read(), 0x41);
        }
    }

    #[test]
    #[serial]
    fn test_read_more_than_8_times() {
        let mut controller = StandardController::new();
        let expected = [0x40, 0x41, 0x40, 0x41, 0x40, 0x40, 0x40, 0x41];
        controller.set_inputs(Buttons {
            a: false,
            b: true,
            select: false,
            start: true,
            up: false,
            down: false,
            left: false,
            right: true,
        });

        controller.write(1);
        controller.write(0);

        for i in 0..=7 {
            assert_eq!(controller.read(), expected[i]);
        }

        assert_eq!(controller.read(), 1);
        assert_eq!(controller.read(), 1);
        assert_eq!(controller.read(), 1);
        assert_eq!(controller.read(), 1);
        assert_eq!(controller.read(), 1);

        controller.write(1);
        controller.write(0);

        for i in 0..=7 {
            assert_eq!(controller.read(), expected[i]);
        }
    }

    #[test]
    #[serial]
    fn test_read_more_than_8_times_no_strobe_toggle() {
        let mut controller = StandardController::new();
        let expected = [0x40, 0x41, 0x40, 0x41, 0x40, 0x40, 0x40, 0x41];
        controller.set_inputs(Buttons {
            a: false,
            b: true,
            select: false,
            start: true,
            up: false,
            down: false,
            left: false,
            right: true,
        });

        controller.write(1);
        controller.write(0);

        for i in 0..=7 {
            assert_eq!(controller.read(), expected[i]);
        }

        assert_eq!(controller.read(), 1);
        assert_eq!(controller.read(), 1);
        assert_eq!(controller.read(), 1);
        assert_eq!(controller.read(), 1);
        assert_eq!(controller.read(), 1);

        // Strobe does not get toggled again -> still always read 1

        for _i in 0..=7 {
            assert_eq!(controller.read(), 1);
        }
    }
}
