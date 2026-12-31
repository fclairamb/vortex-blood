//! The Rust reference for the files with variant or union columns, which its Python package cannot
//! read.
//!
//!     cargo run --release -- gen DIR             writes the fixtures
//!     cargo run --release -- expected FILE...    writes FILE.expected.json next to each file
//!     cargo run --release -- hashes FILE         prints the columns of that JSON
//!     cargo run --release -- stats FILE          prints the statistics of the whole file
//!
//! The hash of a column is the one of tools/oracle/oracle.py. A union is the byte that says it has a
//! value, its type id, then the row of the selected child. A variant is that byte, then:
//!
//! - 0: null; 1: a bool, one byte; 2: an integer, 8 bytes; 3: a float, the 8 bytes of a double
//! - 4: a decimal, its scale in one byte and its value in 16
//! - 5: a string, 6: a binary; the length in 4 bytes, then the bytes
//! - 7: a date in days, 8: a time in microseconds, both in 8 bytes
//! - 9: a timestamp, its unit (0: ns, 1: us, 2: ms, 3: s), whether it is in UTC, then 8 bytes
//! - 11: a list, its length in 4 bytes, then its values
//! - 12: an object, its length in 4 bytes, then its fields sorted by name: a string, then a value

use std::fs;
use std::sync::Arc;

use arrow_schema::{DataType, Field, Fields, TimeUnit as ArrowUnit};
use futures::StreamExt;
use parquet_variant::{Variant, VariantBuilder, VariantDecimal4, VariantDecimal8, VariantDecimal16};
use parquet_variant_compute::{VariantArray, VariantArrayBuilder, shred_variant};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use vortex::VortexSessionDefault;
use vortex::array::arrays::struct_::StructArrayExt;
use vortex::array::arrays::{BoolArray, PrimitiveArray, StructArray, UnionArray, VarBinViewArray};
use vortex::array::validity::Validity;
use vortex::array::{ArrayRef, IntoArray, VortexSessionExecute};
use vortex::arrow::ArrowSessionExt;
use vortex::buffer::ByteBufferMut;
use vortex::dtype::half::f16;
use vortex::dtype::{DType, PType, UnionVariants};
use vortex::editions::{Edition, EditionDeclaration, EditionId, EditionMember, EditionSessionExt};
use vortex::error::{VortexResult, vortex_bail};
use vortex::file::{OpenOptionsSessionExt, WriteOptionsSessionExt};
use vortex::scalar::Scalar;
use vortex::session::VortexSession;
use vortex_parquet_variant::ParquetVariant;

fn length(n: usize, out: &mut Vec<u8>) {
    out.extend((n as u32).to_le_bytes());
}

fn number(s: &Scalar) -> VortexResult<i64> {
    let v = s.as_primitive().pvalue().expect("not null");
    Ok(v.as_i128().expect("an integer") as i64)
}

/// Appends a row of a column.
fn row(s: &Scalar, out: &mut Vec<u8>) -> VortexResult<()> {
    if s.is_null() {
        out.push(0);
        return Ok(());
    }
    out.push(1);
    match s.dtype() {
        DType::Null => {}
        DType::Bool(_) => out.push(s.as_bool().value().expect("not null") as u8),
        DType::Primitive(p, _) => match p {
            PType::F16 | PType::F32 | PType::F64 => {
                let v = s.as_primitive().as_::<f64>().expect("a float");
                match p {
                    PType::F32 => out.extend((v as f32).to_le_bytes()),
                    PType::F64 => out.extend(v.to_le_bytes()),
                    _ => out.extend(f16::from_f64(v).to_le_bytes()),
                }
            }
            _ => {
                let v = s.as_primitive().pvalue().expect("not null").as_i128().expect("an integer");
                out.extend(&v.to_le_bytes()[..p.byte_width()]);
            }
        },
        DType::Decimal(d, _) => {
            let v = s.as_decimal().decimal_value().expect("not null").as_i256();
            let b = v.to_le_bytes();
            out.extend(&b[..if d.precision() <= 38 { 16 } else { 32 }]);
        }
        DType::Utf8(_) => bytes(s.as_utf8().value().expect("not null").as_str().as_bytes(), out),
        DType::Binary(_) => bytes(s.as_binary().value().expect("not null").as_slice(), out),
        DType::Struct(..) => {
            for f in s.as_struct().fields_iter().expect("not null") {
                row(&f, out)?;
            }
        }
        DType::List(..) | DType::FixedSizeList(..) => {
            let items = s.as_list().elements().unwrap_or_default();
            if matches!(s.dtype(), DType::List(..)) {
                length(items.len(), out);
            }
            for x in items {
                row(&x, out)?;
            }
        }
        DType::Extension(e) if e.id().to_string() == "vortex.uuid" => {
            // 16 bytes, without the validity of each.
            for x in s.as_extension().to_storage_scalar().as_list().elements().unwrap_or_default() {
                out.push(number(&x)? as u8);
            }
        }
        DType::Extension(_) => {
            out.pop();
            row(&s.as_extension().to_storage_scalar(), out)?;
        }
        DType::Union(..) => {
            let u = s.as_union();
            out.push(u.type_id().expect("not null"));
            row(&u.child().expect("not null"), out)?;
        }
        DType::Variant(_) => variant(s, out)?,
        t => vortex_bail!("no canonical form for {t}"),
    }
    Ok(())
}

fn bytes(b: &[u8], out: &mut Vec<u8>) {
    length(b.len(), out);
    out.extend(b);
}

/// Appends a value of a variant.
fn variant(s: &Scalar, out: &mut Vec<u8>) -> VortexResult<()> {
    if s.dtype().is_variant() {
        return match s.as_variant().value() {
            Some(v) => variant(v, out),
            None => {
                out.push(0);
                Ok(())
            }
        };
    }
    if s.is_null() {
        out.push(0);
        return Ok(());
    }
    match s.dtype() {
        DType::Bool(_) => out.extend([1, s.as_bool().value().expect("not null") as u8]),
        DType::Primitive(p, _) if p.is_float() => {
            out.push(3);
            out.extend(s.as_primitive().as_::<f64>().expect("a float").to_le_bytes());
        }
        DType::Primitive(..) => {
            out.push(2);
            out.extend(number(s)?.to_le_bytes());
        }
        DType::Decimal(d, _) => {
            out.extend([4, d.scale() as u8]);
            out.extend(&s.as_decimal().decimal_value().expect("not null").as_i256().to_le_bytes()[..16]);
        }
        DType::Utf8(_) => {
            out.push(5);
            bytes(s.as_utf8().value().expect("not null").as_str().as_bytes(), out);
        }
        DType::Binary(_) => {
            out.push(6);
            bytes(s.as_binary().value().expect("not null").as_slice(), out);
        }
        DType::Extension(e) => {
            let v = number(&s.as_extension().to_storage_scalar())?.to_le_bytes();
            let meta = e.serialize_metadata()?;
            match e.id().as_ref() {
                "vortex.date" => out.push(7),
                "vortex.time" => out.push(8),
                "vortex.timestamp" => out.extend([9, meta[0], (meta.len() > 3) as u8]),
                id => vortex_bail!("no canonical form for {id}"),
            }
            out.extend(v);
        }
        DType::List(..) | DType::FixedSizeList(..) => {
            let items = s.as_list().elements().unwrap_or_default();
            out.push(11);
            length(items.len(), out);
            for x in items {
                variant(&x, out)?;
            }
        }
        DType::Struct(..) => {
            let v = s.as_struct();
            // A shredded field that is null is not there. An explicit null is a variant.
            let mut fields: Vec<(String, Scalar)> = v
                .names()
                .iter()
                .map(|n| (n.to_string(), v.field(n.as_ref()).expect("a field")))
                .filter(|(_, x)| !x.is_null())
                .collect();
            fields.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
            out.push(12);
            length(fields.len(), out);
            for (n, x) in fields {
                bytes(n.as_bytes(), out);
                variant(&x, out)?;
            }
        }
        t => vortex_bail!("no canonical form for {t}"),
    }
    Ok(())
}

/// Hashes a column, and the fields of a struct under dotted names.
fn collect(name: &str, rows: &[Scalar], out: &mut Map<String, Value>) -> VortexResult<()> {
    let mut b = Vec::new();
    for s in rows {
        row(s, &mut b)?;
    }
    let nulls = rows.iter().filter(|s| s.is_null()).count();
    let hex: String = Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect();
    out.insert(name.to_string(), json!({"nulls": nulls, "sha256": hex}));
    if let Some(DType::Struct(fields, _)) = rows.first().map(|s| s.dtype()) {
        for (i, n) in fields.names().iter().enumerate() {
            let t = fields.field_by_index(i).expect("a field").as_nullable();
            let kids: Vec<Scalar> =
                rows.iter().map(|s| s.as_struct().field_by_idx(i).unwrap_or_else(|| Scalar::null(t.clone()))).collect();
            collect(&format!("{name}.{n}"), &kids, out)?;
        }
    }
    Ok(())
}

async fn columns(session: &VortexSession, path: &str) -> VortexResult<(u64, Map<String, Value>)> {
    let file = session.open_options().open_path(path).await?;
    let names: Vec<String> = file.dtype().as_struct_fields().names().iter().map(|n| n.to_string()).collect();
    let mut rows: Vec<Vec<Scalar>> = vec![Vec::new(); names.len()];
    let mut stream = file.scan()?.into_array_stream()?;
    let mut ctx = session.create_execution_ctx();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?.execute::<StructArray>(&mut ctx)?;
        for (i, n) in names.iter().enumerate() {
            let a = chunk.unmasked_field_by_name(n)?;
            for k in 0..a.len() {
                rows[i].push(a.execute_scalar(k, &mut ctx)?);
            }
        }
    }
    let mut out = Map::new();
    for (n, r) in names.iter().zip(&rows) {
        collect(n, r, &mut out)?;
    }
    Ok((file.row_count(), out))
}

async fn write(session: &VortexSession, path: String, rows: ArrayRef) -> VortexResult<()> {
    let mut out = ByteBufferMut::empty();
    session.write_options().write(&mut out, rows.to_array_stream()).await?;
    fs::write(&path, out.as_slice())?;
    println!("{path}: {} bytes", out.len());
    Ok(())
}

fn union(n: usize, nulls: bool) -> VortexResult<ArrayRef> {
    let ids: Vec<u8> = (0..n).map(|i| [5u8, 0, 200, 7][(i * 7 + i / 9) % 4]).collect();
    let valid = if nulls { Validity::from_iter((0..n).map(|i| i % 11 != 3)) } else { Validity::NonNullable };
    let ints = PrimitiveArray::from_iter((0..n as i64).map(|i| i * 1000 - 77)).into_array();
    let texts = VarBinViewArray::from_iter_nullable_str((0..n).map(|i| (i % 5 != 1).then(|| format!("text number {}", i % 300)))).into_array();
    let floats = PrimitiveArray::from_option_iter((0..n).map(|i| (i % 3 != 0).then_some(i as f64 / 8.0))).into_array();
    let point = StructArray::from_fields(&[
        ("x", PrimitiveArray::from_iter((0..n as i32).map(|i| i % 100)).into_array()),
        ("on", BoolArray::from_iter((0..n).map(|i| i % 2 == 0)).into_array()),
    ])?
    .into_array();
    let kids = vec![ints, texts, floats, point];
    let types = kids.iter().map(|k| k.dtype().clone()).collect();
    let variants = UnionVariants::try_new(["int", "text", "float", "point"].into(), types, vec![5, 0, 200, 7])?;
    Ok(UnionArray::try_new(PrimitiveArray::new(vortex::buffer::Buffer::from(ids), valid).into_array(), variants, kids)?.into_array())
}

/// A value of each type a variant can have, then objects and lists.
fn value(b: &mut VariantBuilder, i: usize) {
    let at = chrono::DateTime::from_timestamp(1_700_000_000 + i as i64 * 3601, (i as u32 % 1000) * 1_001_000).expect("a time");
    let fine = chrono::DateTime::from_timestamp(1_700_000_000 + i as i64, 123_456_789).expect("a time");
    match i % 24 {
        0 => b.append_value(Variant::Null),
        1 => b.append_value(i % 48 == 1),
        2 => b.append_value((i % 100) as i8),
        3 => b.append_value(-(i as i16)),
        4 => b.append_value(i as i32 * 70_000),
        5 => b.append_value(i as i64 * -5_000_000_000),
        6 => b.append_value(i as f32 / 4.0),
        7 => b.append_value(i as f64 / 7.0),
        8 => b.append_value(VariantDecimal4::try_new(-(i as i32), 2).expect("a decimal")),
        9 => b.append_value(VariantDecimal8::try_new(i as i64 * 10_000_000_000, 5).expect("a decimal")),
        10 => b.append_value(VariantDecimal16::try_new(-(i as i128) * 1_000_000_000_000_000_000_000, 20).expect("a decimal")),
        11 => b.append_value(chrono::NaiveDate::from_ymd_opt(1960 + (i % 90) as i32, 2, 28).expect("a date")),
        12 => b.append_value(at),
        13 => b.append_value(at.naive_utc()),
        14 => b.append_value(fine),
        15 => b.append_value(Variant::TimestampNtzNanos(fine.naive_utc())),
        16 => b.append_value(Variant::Time(at.time())),
        17 => b.append_value(&[0u8, 255, i as u8][..]),
        18 => b.append_value(format!("short {i}").as_str()),
        19 => b.append_value(format!("é{}", "long ".repeat(20 + i % 7)).as_str()),
        20 => {
            let mut l = b.new_list();
            l.append_value(i as i32);
            l.append_value("two");
            l.append_value(Variant::Null);
            l.new_list().finish();
            l.finish();
        }
        21 => {
            // More fields than one byte can count.
            let mut o = b.new_object();
            for k in 0..if i % 240 == 21 { 300 } else { 3 } {
                o.insert(&format!("key {k}"), (k * i) as i64);
            }
            o.finish();
        }
        _ => {
            let mut o = b.new_object();
            o.insert("zeta", i as f64 / 2.0);
            o.insert("alpha", "first");
            o.insert("nothing", Variant::Null);
            {
                let mut p = o.new_object("inner");
                p.insert("deep", i as i64);
                p.finish();
            }
            o.finish();
        }
    }
}

fn variants(n: usize, nulls: bool) -> VariantArray {
    let mut out = VariantArrayBuilder::new(n);
    for i in 0..n {
        if nulls && i % 13 == 4 {
            out.append_null();
            continue;
        }
        let mut b = VariantBuilder::new();
        value(&mut b, i);
        let (m, v) = b.finish();
        out.append_variant(Variant::new(&m, &v));
    }
    out.build()
}

/// Objects whose fields do not always have the type of the shredded column.
fn events(n: usize) -> VariantArray {
    let mut out = VariantArrayBuilder::new(n);
    for i in 0..n {
        if i % 17 == 5 {
            out.append_null();
            continue;
        }
        let mut b = VariantBuilder::new();
        if i % 19 == 6 {
            b.append_value("not an object");
        } else {
            let mut o = b.new_object();
            if i % 7 != 0 { o.insert("id", i as i64); } else { o.insert("id", "none"); }
            if i % 5 != 0 { o.insert("name", format!("name {}", i % 40).as_str()); }
            if i % 3 == 0 { o.insert("extra", i as f64 / 4.0); }
            if i % 4 == 0 { o.insert("name2", Variant::Null); }
            o.insert("at", chrono::DateTime::from_timestamp(1_700_000_000 + i as i64, 5000).expect("a time"));
            {
                let mut l = o.new_list("tags");
                for k in 0..i % 4 {
                    if k == 2 { l.append_value(k as i32); } else { l.append_value(format!("tag {k}").as_str()); }
                }
                l.finish();
            }
            {
                let mut p = o.new_object("place");
                p.insert("x", i as i32 % 90);
                if i % 6 == 0 { p.insert("y", true); }
                p.finish();
            }
            o.finish();
        }
        let (m, v) = b.finish();
        out.append_variant(Variant::new(&m, &v));
    }
    out.build()
}

fn shredded(n: usize) -> VariantArray {
    let field = |n: &str, t: DataType| Field::new(n, t, true);
    let t = DataType::Struct(Fields::from(vec![
        field("id", DataType::Int64),
        field("name", DataType::Utf8),
        field("at", DataType::Timestamp(ArrowUnit::Microsecond, Some("UTC".into()))),
        field("tags", DataType::List(Arc::new(field("item", DataType::Utf8)))),
        field("place", DataType::Struct(Fields::from(vec![field("x", DataType::Int32)]))),
    ]));
    shred_variant(&events(n), &t).expect("shredded")
}

async fn generate(session: &VortexSession, dir: &str) -> VortexResult<()> {
    let from = |v: VariantArray| ParquetVariant::from_arrow_variant(&v, &session.arrow());
    let n = 3000;
    let count = PrimitiveArray::from_iter(0..n as i32).into_array();
    let some = StructArray::from_fields(&[("n", count.clone()), ("u", union(n, false)?), ("v", union(n, true)?)])?;
    write(session, format!("{dir}/union.vortex"), some.into_array()).await?;
    let inside = StructArray::from_fields(&[("u", union(n, true)?), ("n", count.clone())])?.into_array();
    write(session, format!("{dir}/union_nested.vortex"), StructArray::from_fields(&[("s", inside)])?.into_array()).await?;
    let a = StructArray::from_fields(&[("n", count.clone()), ("v", from(variants(n, true))?), ("w", from(variants(n, false))?)])?;
    write(session, format!("{dir}/variant.vortex"), a.into_array()).await?;
    let a = StructArray::from_fields(&[("n", count), ("v", from(shredded(n))?), ("i", {
        shredded_ints(n).and_then(|v| ParquetVariant::from_arrow_variant(&v, &session.arrow()))?
    })])?;
    write(session, format!("{dir}/variant_shredded.vortex"), a.into_array()).await
}

/// A count, or the bytes of a bound like in the hash.
fn statistic(v: &Scalar) -> VortexResult<Value> {
    let mut out = Vec::new();
    row(v, &mut out)?;
    Ok(Value::from(out.iter().map(|b| format!("{b:02x}")).collect::<String>()))
}

/// Integers, and a few values that are something else.
fn shredded_ints(n: usize) -> VortexResult<VariantArray> {
    let mut out = VariantArrayBuilder::new(n);
    for i in 0..n {
        match i % 10 {
            3 => out.append_null(),
            6 => out.append_variant(Variant::Null),
            8 => out.append_variant(Variant::from("text")),
            _ => out.append_variant(Variant::from(i as i64 * 3)),
        }
    }
    Ok(shred_variant(&out.build(), &DataType::Int64).expect("shredded"))
}

/// The union type is in no edition yet. This one allows it, on top of the stable ones.
static UNION: EditionDeclaration = EditionDeclaration {
    edition: Edition { id: EditionId::new("fixtures", 2026, 12, 0), immutable: false, min_library_version: None },
    added: &[EditionMember::array(&"vortex.union")],
};

#[tokio::main]
async fn main() -> VortexResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let session = VortexSession::default();
    vortex_parquet_variant::initialize(&session);
    session.register_edition(&UNION)?;
    session.enable_edition(UNION.edition.id)?;
    match args.first().map(String::as_str) {
        Some("gen") => generate(&session, &args[1]).await,
        Some("expected") => {
            for p in &args[1..] {
                let (rows, columns) = columns(&session, p).await?;
                let text = serde_json::to_string_pretty(&json!({"columns": columns, "rows": rows})).expect("json");
                fs::write(format!("{p}.expected.json"), text + "\n")?;
            }
            Ok(())
        }
        Some("hashes") => {
            println!("{}", Value::Object(columns(&session, &args[1]).await?.1));
            Ok(())
        }
        Some("stats") => {
            let mut out = Map::new();
            let file = session.open_options().open_path(&args[1]).await?;
            if let Some(s) = file.file_stats() {
                for (p, a) in s.paths().iter().zip(s.aggregates().iter()) {
                    let name: Vec<String> = p.parts().iter().map(|f| f.as_name().unwrap_or_default().to_string()).collect();
                    let mut entry = Map::new();
                    for x in a.iter() {
                        let Some(v) = x.value().clone().into_inner() else { continue };
                        if !v.is_null() {
                            entry.insert(x.aggregate_fn().id().to_string(), statistic(&v)?);
                        }
                    }
                    out.insert(name.join("."), Value::Object(entry));
                }
            }
            println!("{}", Value::Object(out));
            Ok(())
        }
        _ => vortex_bail!("usage: reference gen DIR | expected FILE... | hashes FILE | stats FILE"),
    }
}
