//! Function lists and formula steps from the kernel.

use std::io;

/// Every function the wizard may offer.
pub const FUNCTIONS: &str = ".uno:ElyFunctions";

/// One function's description and parameters.
pub const FUNCTION: &str = ".uno:ElyFunction";

/// The next part of a formula, or that part evaluated.
pub const EVALUATE: &str = ".uno:ElyEvaluate";

/// One function in the wizard list.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub name: String,
    pub category: String,
    pub signature: String,
}

/// One parameter of a function.
#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub description: String,
    pub optional: bool,
}

/// One function, as the wizard shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Detail {
    pub name: String,
    pub description: String,
    pub signature: String,
    pub parameters: Vec<Parameter>,
}

/// One evaluation step.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub formula: String,
    pub next: String,
    pub value: String,
    pub done: bool,
}

/// The query for one function.
pub fn function_query(name: &str) -> String {
    format!("{FUNCTION}?name={}", super::encode(name))
}

/// The query for one step. Empty `formula` reads the cell.
pub fn evaluate_query(address: &str, formula: &str, advance: bool) -> String {
    format!(
        "{EVALUATE}?address={}&formula={}&advance={}",
        super::encode(address),
        super::encode(formula),
        if advance { "1" } else { "0" }
    )
}

fn parse(json: &str) -> io::Result<serde_json::Value> {
    serde_json::from_str(json)
        .map_err(|error| io::Error::other(format!("bad formula read: {error}")))
}

fn text(value: &serde_json::Value, key: &str) -> io::Result<String> {
    value[key]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| io::Error::other(format!("no {key} in {value}")))
}

/// Parses `.uno:ElyFunctions`.
pub fn functions(json: &str) -> io::Result<Vec<Function>> {
    let value = parse(json)?;
    value["functions"]
        .as_array()
        .ok_or_else(|| io::Error::other(format!("no functions in {value}")))?
        .iter()
        .map(|entry| {
            Ok(Function {
                name: text(entry, "name")?,
                category: text(entry, "category")?,
                signature: text(entry, "signature")?,
            })
        })
        .collect()
}

/// Parses `.uno:ElyFunction`.
pub fn detail(json: &str) -> io::Result<Detail> {
    let value = parse(json)?;
    if value["error"] == "name" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the kernel lists no such function",
        ));
    }
    let parameters = value["parameters"]
        .as_array()
        .ok_or_else(|| io::Error::other(format!("no parameters in {value}")))?
        .iter()
        .map(|entry| {
            Ok(Parameter {
                name: text(entry, "name")?,
                description: text(entry, "description")?,
                optional: entry["optional"].as_bool().ok_or_else(|| {
                    io::Error::other(format!("a parameter has no optional flag: {entry}"))
                })?,
            })
        })
        .collect::<io::Result<_>>()?;
    Ok(Detail {
        name: text(&value, "name")?,
        description: text(&value, "description")?,
        signature: text(&value, "signature")?,
        parameters,
    })
}

/// Parses `.uno:ElyEvaluate`.
pub fn step(json: &str) -> io::Result<Step> {
    let value = parse(json)?;
    if value["error"] == "address" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the address names no cell on a sheet",
        ));
    }
    Ok(Step {
        formula: text(&value, "formula")?,
        next: text(&value, "next")?,
        value: text(&value, "value")?,
        done: value["done"]
            .as_bool()
            .ok_or_else(|| io::Error::other(format!("no done in {value}")))?,
    })
}
