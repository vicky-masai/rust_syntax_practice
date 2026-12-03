use std::string::String;
pub fn runner() {
    string_variable();
    num_variable();
}
fn string_variable() {
    //Static string
    let name = "Vicky";
    let email = "vicky@gmail.com";
    let address = "India";
    let phone = "82982374682736487623";
    let role_work = "Engineer";
    println!(
        "Statics Stings: \n\n{}\n{}\n{}\n{}\n{}\n",
        name, email, phone, address, role_work
    );

    //Dynamic Stirng
    let mut user_data = String::from("Vicky");
    user_data.push_str(" Kumar \n");
    user_data.push_str("vicky@gmail.com \n");
    user_data.push_str("India \n");
    user_data.push_str("82982374682736487623 \n");
    user_data.push_str("Engineer\n");
    println!("Dynamics stings: \n{}", user_data);
}

fn num_variable() {
    let a = 10;
    let b = 10.10;
    println!("{}, {}", a, b);
}
