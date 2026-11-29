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
}
