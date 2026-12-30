//! Vectors, matrices and bits for scripts.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use mlua::{Error, FromLua, IntoLua, Lua, Value, Variadic};
use orbiter_core::glam::{DMat3, DVec3};

use crate::functions::Functions;
use crate::values::{Matrix, Vector, expected};

// ANCHOR: operand
/// A number or a vector: both can stand on each side of an operation.
#[derive(Clone, Copy, Debug)]
enum Operand {
    Number(f64),
    Vector(DVec3),
}

impl FromLua for Operand {
    fn from_lua(value: Value, lua: &Lua) -> mlua::Result<Self> {
        if let Some(number) = lua.coerce_number(value.clone())? {
            return Ok(Self::Number(number));
        }
        let vector = Vector::from_lua(value.clone(), lua);
        vector
            .map(|Vector(vector)| Self::Vector(vector))
            .map_err(|_| expected("a vector or a number", &value))
    }
}

impl IntoLua for Operand {
    fn into_lua(self, lua: &Lua) -> mlua::Result<Value> {
        match self {
            Self::Number(number) => number.into_lua(lua),
            Self::Vector(vector) => Vector(vector).into_lua(lua),
        }
    }
}

/// Applies an operation to two numbers, or to all parts of two vectors.
fn apply(one: Operand, other: Operand, with: fn(f64, f64) -> f64) -> Operand {
    use Operand::*;
    let [one, other] = match (one, other) {
        (Number(one), Number(other)) => return Number(with(one, other)),
        (one, other) => [one, other].map(|operand| match operand {
            Number(number) => DVec3::splat(number),
            Vector(vector) => vector,
        }),
    };
    Vector(DVec3::from_array(std::array::from_fn(|axis| {
        with(one[axis], other[axis])
    })))
}

type Operation<T> = fn(T, T) -> T;

const OPERATIONS: [(&str, Operation<f64>); 4] = [
    ("add", |a, b| a + b),
    ("sub", |a, b| a - b),
    ("mul", |a, b| a * b),
    ("div", |a, b| a / b),
];
// ANCHOR_END: operand

/// A number as 32 bits, as in C++.
#[derive(Clone, Copy, Debug)]
struct Bits(u32);

impl FromLua for Bits {
    fn from_lua(value: Value, lua: &Lua) -> mlua::Result<Self> {
        let number = lua.coerce_number(value.clone())?;
        let number = number.ok_or_else(|| expected("a number", &value))?;
        // A negative number has the bits that C++ gives it.
        Ok(Self(number as i64 as u32))
    }
}

const BITS: [(&str, Operation<u32>); 8] = [
    ("band", |a, b| a & b),
    ("bxor", |a, b| a ^ b),
    ("mask", |a, b| a & !b),
    ("lshift", |a, b| a.checked_shl(b).unwrap_or(0)),
    ("rshift", |a, b| a.checked_shr(b).unwrap_or(0)),
    ("arshift", |a, b| {
        (a.cast_signed() >> b.min(31)).cast_unsigned()
    }),
    ("rol", u32::rotate_left),
    ("ror", u32::rotate_right),
];

/// Adds the tables `vec`, `mat` and `bit`.
pub(crate) fn add(lua: &Lua) -> mlua::Result<()> {
    let globals = lua.globals();

    let table = lua.create_table()?;
    let vec = Functions::new(lua, "vec", table.clone());
    for (name, operation) in OPERATIONS {
        vec.add(name, move |_, (one, other): (Operand, Operand)| {
            Ok(apply(one, other, operation))
        })?;
    }
    vec.add("set", |_, (x, y, z)| Ok(Vector(DVec3::new(x, y, z))))?;
    vec.add("dotp", |_, (a, b): (Vector, Vector)| Ok(a.0.dot(b.0)))?;
    vec.add("crossp", |_, (a, b): (Vector, Vector)| {
        Ok(Vector(a.0.cross(b.0)))
    })?;
    vec.add("length", |_, a: Vector| Ok(a.0.length()))?;
    vec.add("dist", |_, (a, b): (Vector, Vector)| Ok(a.0.distance(b.0)))?;
    vec.add("unit", |_, a: Vector| Ok(Vector(a.0 / a.0.length())))?;
    globals.set("vec", table)?;

    let table = lua.create_table()?;
    let mat = Functions::new(lua, "mat", table.clone());
    mat.add("identity", |_, ()| Ok(Matrix(DMat3::IDENTITY)))?;
    mat.add("mul", |_, (m, v): (Matrix, Vector)| Ok(Vector(m.0 * v.0)))?;
    mat.add("tmul", |_, (m, v): (Matrix, Vector)| {
        Ok(Vector(m.0.transpose() * v.0))
    })?;
    mat.add("mmul", |_, (a, b): (Matrix, Matrix)| Ok(Matrix(a.0 * b.0)))?;
    mat.add("rotm", |_, (axis, angle): (Vector, f64)| {
        if (axis.0.length_squared() - 1.0).abs() > 1e-6 {
            return Err(Error::runtime("the axis must have the length 1"));
        }
        Ok(Matrix(DMat3::from_axis_angle(axis.0.normalize(), angle)))
    })?;
    globals.set("mat", table)?;

    let table = lua.create_table()?;
    let bit = Functions::new(lua, "bit", table.clone());
    for (name, operation) in BITS {
        bit.add(name, move |_, (a, b): (Bits, Bits)| Ok(operation(a.0, b.0)))?;
    }
    bit.add("bnot", |_, a: Bits| Ok(!a.0))?;
    bit.add("bor", |_, all: Variadic<Bits>| {
        Ok(all.iter().fold(0, |sum, bits| sum | bits.0))
    })?;
    bit.add("anyset", |_, (a, mask): (Bits, Bits)| Ok(a.0 & mask.0 != 0))?;
    bit.add("allset", |_, (a, mask): (Bits, Bits)| {
        Ok(a.0 & mask.0 == mask.0)
    })?;
    globals.set("bit", table)
}
