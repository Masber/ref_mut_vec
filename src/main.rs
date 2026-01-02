#[derive(Debug)]
pub struct MyStructA {
    pub value: u8,
}

impl From<MyStructB> for MyStructA {
    fn from(struct_b: MyStructB) -> MyStructA {
        MyStructA {
            value: struct_b.value,
        }
    }
}

pub struct MyStructB {
    pub value: u8,
}

pub fn convert_and_retain_big(my_struct_b_vec: &mut Vec<MyStructB>) -> &mut Vec<MyStructA> {
    let my_struct_a_vec: &mut Vec<MyStructA> = my_struct_b_vec
        .mut()
        .map(|struct_b| struct_b.into())
        .collect();

    retain_big(my_struct_a_vec);

    my_struct_a_vec
}

pub fn retain_big(my_struct_a_vec: &mut Vec<MyStructA>) {
    my_struct_a_vec.retain(|my_struct| my_struct.value > 5)
}

pub fn main() {
    let my_struct_b_vec: &mut Vec<MyStructB> =
        &mut vec![MyStructB { value: 10 }, MyStructB { value: 2 }];

    let my_struct_a_vec: &mut Vec<MyStructA> = convert_and_retain_big(my_struct_b_vec);

    println!("my struct a:\n{:?}", my_struct_a_vec);
}
