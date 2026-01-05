use jsonrpsee::types::Params;

pub fn say_hello() -> &'static str {
    "Hello from jsonrpsee"
}

pub fn say_hello_with_params(param: Params) -> &'static str {
    let para = param;

    println!("para: {:?}", para);

    return "Hello from jsonrpsee";
}

pub fn get_health() -> &'static str {
    "Hello from Health"
}

pub fn get_version() -> &'static str {
    "Version test"
}

pub fn get_slot() -> &'static str {
    "slot test"
}

pub fn get_block_height() -> &'static str {
    "block height test"
}
