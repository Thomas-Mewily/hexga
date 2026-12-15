trait to GetPrimitive<T> and how to store an RValue path to it.

RValue are always an fixed size array or span of it (for the offset, or enum variant index, or indexing?).

Self always impl GetPrimitive<Self>


struct Vec3 { x: float, y: float, z: float}

impl GetPrimitive<float>
{
    type Location = u8;
}

So Vec3 contains a Vec3 (so command working with Vec3 work), but also expose 3 float internally. It's a like a way to expose, get/set (multiple trait for each specific action) take stock/know how stuff are stored with a little bit of reflection


Shoudl also support reflection to get the struct field, or enum variant name.

enum IntOrFloatPath
{
    Int(<T as GetPrimitive<int>>::Location),
    Float(<T as GetPrimitive<float>>::Location),
}