/****************************************************************************************************************************************
 *                                                   Project: Rust GPIO
 *                                                   Version: 0.1.0
 *                                                   Date: 01.03.2026
 *                                                   Author: Korawit 'Tony' Utai
 * 
 *****************************************************************************************************************************************/

use rppal::gpio::Gpio;
 use std::error::Error;
 use tokio::time::{interval,Duration};


//gpio input lol
 const PIN_RED: u8 = 17;
 const PIN_YELLOW: u8 = 27;
 const PIN_GREEN: u8 = 22;

 //access over tokio+
 const BLINK_DURATION: Duration = Duration::from_millis(500);


#[tokio::main]

async fn main() -> Result<(), Box<dyn Error>> {
    println!("LED blinker started!");
    println!("Pin: Red=GPIO{PIN_RED},Yellow=GPIO{PIN_YELLOW},Green{PIN_GREEN}");
    println!("Press Ctrl+C to stop/ Drücke Strg+C zum Stop");

    let gpio = Gpio::new()?;

    let mut led_red = gpio.get(PIN_RED)?.into_output();
    let mut led_yellow = gpio.get(PIN_YELLOW)?.into_output();
    let mut led_green = gpio.get(PIN_GREEN)?.into_output();

    led_red.set_low();
    led_yellow.set_low();
    led_green.set_low();


    let mut ticker = interval(BLINK_DURATION);
    let mut step:u8 = 0;


    loop{
        ticker.tick().await;
 
        match step % 3 {
            0 => {
                led_green.set_low();
                led_red.set_high();
                println!("RED");
            }
            1 => {
                led_red.set_low();
                led_yellow.set_high();
                println!("YELLOW");
            }
            2 => {
                led_yellow.set_low();
                led_green.set_high();
                println!("GREEN");
            }
            _ => unreachable!(),
        }

        step = step.wrapping_add(1);
    }
}



    



 



 












