fn main() {
    let temperature = 20;
    println!("Temperature is {}", temperature);

    let mut temperature_celsius = 25.0;
    temperature_celsius = temperature_celsius * 9.0/5.0 + 32.0;
    println!("Temperature in Fahrenheit is {}", temperature_celsius);
}
