use hexga::prelude::*;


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

    let mut v = Vec2::ONE;
    v.y = 10.;

    let _x = &v.x;
    //map_on!(i32, );
}
