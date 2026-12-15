use hexga::prelude::*;
    type T=i32;
    const N:usize=0;

fn _f() -> [T;N]
{
    todo!();
}

fn main()
{
    dbg!(PathBuf::current());
    let readme = Asset::<String>::load_or_default("README copy.txt");
    dbg!(&readme);
    dbg!(&readme.get_path());

    let s = readme.to_ron().unwrap();
    info!("{}", &s);
    println!("{}", s);

    type T=i32;
    const N:usize=0;

    let _ : [T;N] = [];

    //map_on!(i32, );
}
