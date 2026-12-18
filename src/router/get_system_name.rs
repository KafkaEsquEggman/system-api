use sysinfo::System;

pub fn get_name() -> (u16, &'static str, String) {
    return (
        200, 
        "OK", 
        format!("<h1>Sistema: {:?}</h1>", System::name())
    );
}