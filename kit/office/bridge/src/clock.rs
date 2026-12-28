#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen]
    extern "C" {
        pub type Date;
        #[wasm_bindgen(constructor)]
        pub fn new() -> Date;
        #[wasm_bindgen(method, js_name = getFullYear)]
        pub fn year(this: &Date) -> u32;
        #[wasm_bindgen(method, js_name = getMonth)]
        pub fn month(this: &Date) -> u32;
        #[wasm_bindgen(method, js_name = getDate)]
        pub fn day(this: &Date) -> u32;
        #[wasm_bindgen(method, js_name = getHours)]
        pub fn hour(this: &Date) -> u32;
        #[wasm_bindgen(method, js_name = getMinutes)]
        pub fn minute(this: &Date) -> u32;
        #[wasm_bindgen(method, js_name = getSeconds)]
        pub fn second(this: &Date) -> u32;
    }
}

#[cfg(target_arch = "wasm32")]
pub fn now() -> Option<[u32; 6]> {
    let now = browser::Date::new();
    let date = [now.year(), now.month() + 1, now.day()];
    let time = [now.hour(), now.minute(), now.second()];
    Some([date[0], date[1], date[2], time[0], time[1], time[2]])
}

#[cfg(not(target_arch = "wasm32"))]
pub fn now() -> Option<[u32; 6]> {
    None
}
