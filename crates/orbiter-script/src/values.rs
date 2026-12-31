//! What goes back and forth between Lua and Rust: vectors, matrices, handles, and texts.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use std::ptr;

use bevy::prelude::Entity;
use mlua::{Error, FromLua, IntoLua, LightUserData, Lua, Table, Value};
use orbiter_core::glam::{DMat3, DQuat, DVec3};

// ANCHOR: vector
/// A vector. In Lua it is a table with the fields `x`, `y` and `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Vector(pub(crate) DVec3);

impl IntoLua for Vector {
    fn into_lua(self, lua: &Lua) -> mlua::Result<Value> {
        let table = lua.create_table_with_capacity(0, 3)?;
        for (name, part) in ["x", "y", "z"].into_iter().zip(self.0.to_array()) {
            table.raw_set(name, part)?;
        }
        Ok(Value::Table(table))
    }
}

impl FromLua for Vector {
    fn from_lua(value: Value, lua: &Lua) -> mlua::Result<Self> {
        let table = value
            .as_table()
            .ok_or_else(|| expected("a vector", &value))?;
        let vector = vector_in(table, lua)?.ok_or_else(|| expected("a vector", &value));
        vector.map(Self)
    }
}
// ANCHOR_END: vector

/// The number in a value, if it is one. Lua 5.1 knows only one kind of numbers, but `mlua`
/// gives those without a fraction another name.
pub(crate) fn number(value: &Value) -> Option<f64> {
    match *value {
        Value::Integer(number) => Some(number as f64),
        Value::Number(number) => Some(number),
        _ => None,
    }
}

/// The vector in a table, if it has three numbers with these names.
fn vector_in(table: &Table, lua: &Lua) -> mlua::Result<Option<DVec3>> {
    let mut parts = [0.0; 3];
    for (name, part) in ["x", "y", "z"].into_iter().zip(&mut parts) {
        match lua.coerce_number(table.get(name)?)? {
            Some(number) => *part = number,
            None => return Ok(None),
        }
    }
    Ok(Some(parts.into()))
}

/// Tells somebody that this is not what a function wants. C++: `Interpreter::AssertPrmType`.
pub(crate) fn expected(what: &str, given: &Value) -> Error {
    let given = given.type_name();
    Error::runtime(format!("expected {what}, not {given}"))
}

// ANCHOR: parcel
/// What can go from one script to another one. Each has a Lua of its own, and a table of
/// one means nothing to the other. C++: `lua_crosscall`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Parcel {
    Nothing,
    Flag(bool),
    Number(f64),
    Text(Vec<u8>),
    Thing(Handle),
    Vector(DVec3),
}

impl From<&Value> for Parcel {
    fn from(value: &Value) -> Self {
        let vector = |table: &Table| {
            let part = |name| number(&table.raw_get(name).ok()?);
            Some(DVec3::new(part("x")?, part("y")?, part("z")?))
        };
        match value {
            Value::Boolean(flag) => Self::Flag(*flag),
            Value::String(text) => Self::Text(text.as_bytes().to_vec()),
            Value::Table(table) => vector(table).map_or(Self::Nothing, Self::Vector),
            value => match (number(value), Handle::from_value(value)) {
                (Some(number), _) => Self::Number(number),
                (_, Ok(handle)) => Self::Thing(handle),
                _ => Self::Nothing,
            },
        }
    }
}

impl FromLua for Parcel {
    fn from_lua(value: Value, _: &Lua) -> mlua::Result<Self> {
        Ok(Self::from(&value))
    }
}

impl IntoLua for Parcel {
    fn into_lua(self, lua: &Lua) -> mlua::Result<Value> {
        match self {
            Self::Nothing => Ok(Value::Nil),
            Self::Flag(flag) => flag.into_lua(lua),
            Self::Number(number) => number.into_lua(lua),
            Self::Text(text) => lua.create_string(text)?.into_lua(lua),
            Self::Thing(handle) => handle.into_lua(lua),
            Self::Vector(vector) => Vector(vector).into_lua(lua),
        }
    }
}
// ANCHOR_END: parcel

/// The names of the fields of a matrix, row by row.
const FIELDS: [&str; 9] = [
    "m11", "m12", "m13", "m21", "m22", "m23", "m31", "m32", "m33",
];

/// A matrix, with the field `m12` in the first row and the second column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Matrix(pub(crate) DMat3);

impl From<DQuat> for Matrix {
    fn from(turn: DQuat) -> Self {
        Self(DMat3::from_quat(turn))
    }
}

impl IntoLua for Matrix {
    fn into_lua(self, lua: &Lua) -> mlua::Result<Value> {
        let table = lua.create_table_with_capacity(0, 9)?;
        // The numbers of `glam` go column by column.
        let rows = self.0.transpose().to_cols_array();
        for (name, number) in FIELDS.into_iter().zip(rows) {
            table.raw_set(name, number)?;
        }
        Ok(Value::Table(table))
    }
}

impl FromLua for Matrix {
    fn from_lua(value: Value, lua: &Lua) -> mlua::Result<Self> {
        let table = value
            .as_table()
            .ok_or_else(|| expected("a matrix", &value))?;
        let mut rows = [0.0; 9];
        for (name, number) in FIELDS.into_iter().zip(&mut rows) {
            let field = lua.coerce_number(table.get(name)?)?;
            *number = field.ok_or_else(|| expected("a matrix", &value))?;
        }
        Ok(Self(DMat3::from_cols_array(&rows).transpose()))
    }
}

// ANCHOR: handle
/// Something that a script can hold in its hand and give back, but not look into: a ship, a
/// planet, a tank or an engine. C++: `OBJHANDLE`, `THRUSTER_HANDLE` and many others.
///
/// In Lua it is a *light userdata*, which is a number that looks like an address. The
/// original has real addresses there. We have the number of an entity, and nobody ever
/// follows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Handle(pub(crate) u64);

impl From<Entity> for Handle {
    fn from(entity: Entity) -> Self {
        Self(entity.to_bits())
    }
}

impl TryFrom<Handle> for Entity {
    type Error = Error;

    fn try_from(handle: Handle) -> mlua::Result<Self> {
        let entity =
            Self::try_from_bits(handle.0).filter(|_| handle.0 < Handle::OTHERS);
        entity.ok_or_else(|| Error::runtime("this is not the handle of an object"))
    }
}
// ANCHOR_END: handle

// ANCHOR: numbered
/// Something that is no entity, but one of many of its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Kind {
    /// A radio station on the ground: the number of the body and that of the station.
    Station,
    /// The parts of a ship while a script describes it.
    Tank,
    Engine,
    Group,
    Port,
    Attachment,
    /// A motion, and a part of an animation that has one.
    Motion,
    MovingPart,
    /// A wing and a rudder.
    Airfoil,
    Rudder,
}

impl Handle {
    /// The number of an entity never becomes so large: its upper half says how often its
    /// place in the memory has been used before.
    const OTHERS: u64 = 0xffff << 48;

    pub(crate) fn numbered(kind: Kind, number: usize) -> Self {
        Self(Self::OTHERS | (kind as u64) << 40 | number as u64)
    }

    /// The number of a handle, if it is of this kind.
    pub(crate) fn number(self, kind: Kind) -> Option<usize> {
        let first = Self::numbered(kind, 0).0;
        let number = self.0.checked_sub(first).filter(|&number| number < 1 << 40);
        number.and_then(|number| usize::try_from(number).ok())
    }
}
// ANCHOR_END: numbered

impl Handle {
    /// The handle in a value, if it is one.
    pub(crate) fn from_value(value: &Value) -> mlua::Result<Self> {
        match value {
            Value::LightUserData(LightUserData(address)) => {
                Ok(Self(address.addr() as u64))
            }
            other => Err(expected("a handle", other)),
        }
    }
}

impl IntoLua for Handle {
    fn into_lua(self, _: &Lua) -> mlua::Result<Value> {
        let address = ptr::without_provenance_mut(self.0 as usize);
        Ok(Value::LightUserData(LightUserData(address)))
    }
}

impl FromLua for Handle {
    fn from_lua(value: Value, _: &Lua) -> mlua::Result<Self> {
        Self::from_value(&value)
    }
}

// ANCHOR: words
/// A value as the terminal shows it. C++: `Interpreter::lua_tostringex`.
pub(crate) fn words(value: &Value) -> String {
    match value {
        Value::Nil => "nil".to_owned(),
        Value::Boolean(flag) => flag.to_string(),
        Value::Table(table) => describe(table),
        Value::Function(_) => "[function]".to_owned(),
        Value::LightUserData(LightUserData(address)) => {
            format!("{:#x} [data]", address.addr())
        }
        other => other.to_string().unwrap_or_default(),
    }
}

/// A table in words. A table inside of it is not opened, because it could contain the
/// outer one.
fn describe(table: &Table) -> String {
    let number = |name: &str| number(&table.raw_get(name).ok()?);
    let numbers = |names: &[&str]| -> Option<Vec<f64>> {
        let is_all = table.pairs::<Value, Value>().count() == names.len();
        is_all.then(|| names.iter().map(|name| number(name)).collect())?
    };
    if let Some(parts) = numbers(&["x", "y", "z"]) {
        let parts: Vec<_> = parts.into_iter().map(general).collect();
        return format!("[{}]", parts.join(" "));
    }
    if let Some(entries) = numbers(&FIELDS) {
        let entries: Vec<_> = entries.into_iter().map(general).collect();
        let widths = [0, 1, 2].map(|column| {
            let column = entries.iter().skip(column).step_by(3);
            column.map(String::len).max().unwrap_or(0)
        });
        let rows = entries.chunks(3).map(|row| {
            let row = row.iter().zip(widths);
            let row: Vec<_> = row.map(|(it, width)| format!("{it:>width$}")).collect();
            format!("[{}]", row.join(" "))
        });
        return rows.collect::<Vec<_>>().join("\n");
    }
    // A table can also be the name of a field.
    let words = |value: &Value| match value {
        Value::Table(_) => "[table]".to_owned(),
        value => words(value),
    };
    let pairs = table.pairs::<Value, Value>().flatten();
    let lines = pairs.map(|(key, value)| format!("{}={}", words(&key), words(&value)));
    lines.collect::<Vec<_>>().join("\n")
}
// ANCHOR_END: words

/// A number with six digits, as `%g` writes it in C.
pub(crate) fn general(value: f64) -> String {
    let shorten = |text: String| match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.').to_owned(),
        false => text,
    };
    let rounded = format!("{value:.5e}");
    let parts = rounded.split_once('e');
    let Some((mantissa, Ok(exponent))) =
        parts.map(|(it, power)| (it, power.parse::<i32>()))
    else {
        return value.to_string();
    };
    if let decimals @ 0..=9 = 5 - exponent {
        return shorten(format!("{value:.*}", decimals as usize));
    }
    let sign = if exponent < 0 { '-' } else { '+' };
    let mantissa = shorten(mantissa.to_owned());
    format!("{mantissa}e{sign}{:02}", exponent.abs())
}

#[cfg(test)]
mod tests {
    use bevy::prelude::World;

    use super::*;

    #[test]
    fn a_handle_knows_what_it_is() {
        let mut world = World::new();
        let entity = world.spawn_empty().id();
        let handle = Handle::from(entity);
        assert_eq!(Entity::try_from(handle).ok(), Some(entity));
        assert_eq!(handle.number(Kind::Tank), None);

        let tank = Handle::numbered(Kind::Tank, 3);
        assert_eq!(tank.number(Kind::Tank), Some(3));
        assert_eq!(tank.number(Kind::Station), None);
        assert_eq!(tank.number(Kind::Engine), None);
        assert!(Entity::try_from(tank).is_err());
    }

    #[test]
    fn whole_numbers_are_numbers() -> mlua::Result<()> {
        let lua = Lua::new();
        let vector: Value = lua.load("{x = 1, y = -2, z = 0.5}").eval()?;
        assert_eq!(words(&vector), "[1 -2 0.5]");
        let parcel = Parcel::Vector(DVec3::new(1.0, -2.0, 0.5));
        assert_eq!(Parcel::from(&vector), parcel);
        let numbers: Vec<Value> = lua.load("{50, 0.5, '50', true}").eval()?;
        let numbers: Vec<_> = numbers.iter().map(number).collect();
        assert_eq!(numbers, [Some(50.0), Some(0.5), None, None]);
        Ok(())
    }

    #[test]
    fn numbers_look_as_in_c() {
        let numbers = [
            (0.0, "0"),
            (1.0, "1"),
            (-0.5, "-0.5"),
            (123_456.7, "123457"),
            (1_234_567.0, "1.23457e+06"),
            (1e-5, "1e-05"),
            (0.000_123_4, "0.0001234"),
            (999_999.6, "1e+06"),
            (6.67e-11, "6.67e-11"),
        ];
        for (number, text) in numbers {
            assert_eq!(general(number), text);
        }
    }
}
