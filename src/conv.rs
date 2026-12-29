use std::collections::HashMap;
use std::fmt::{Debug, Display, Formatter};

use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString};
use pyo3::{IntoPyObjectExt, exceptions};
use serde::de::{DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::YamlConfigDocument;
use crate::pyutil::ClonePyRef;

pub(crate) type YcdDict = HashMap<String, YcdValueType>;
pub(crate) type YcdList = Vec<YcdValueType>;
#[derive(Debug)]
pub(crate) struct YHashMap<K, V>(pub(crate) HashMap<K, V>);

impl<K: Debug, V: Debug> Display for YHashMap<K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl ClonePyRef for YcdDict {
    fn clone_pyref(&self, py: Python) -> Self {
        self.iter()
            .map(|(k, v)| (k.clone(), v.clone_pyref(py)))
            .collect()
    }
}

impl ClonePyRef for YcdList {
    fn clone_pyref(&self, py: Python) -> Self {
        self.iter().map(|v| v.clone_pyref(py)).collect()
    }
}

#[derive(Debug, IntoPyObject, IntoPyObjectRef)]
pub(crate) struct PyYamlConfigDocument(pub(crate) Py<YamlConfigDocument>);

impl PyYamlConfigDocument {
    pub(crate) fn clone_ref(&self, py: Python) -> PyYamlConfigDocument {
        self.0.clone_ref(py).into()
    }
    pub(crate) fn getattr(&self, py: Python, attr: &str) -> PyResult<Py<PyAny>> {
        self.0.getattr(py, attr)
    }
    pub(crate) fn borrow<'py>(&'py self, py: Python<'py>) -> PyRef<'py, YamlConfigDocument> {
        self.0.borrow(py)
    }
    pub(crate) fn borrow_mut<'py>(&'py self, py: Python<'py>) -> PyRefMut<'py, YamlConfigDocument> {
        self.0.borrow_mut(py)
    }
}

#[derive(Serialize, Debug, Default)]
#[serde(untagged)]
pub(crate) enum YcdValueType {
    Ycd(PyYamlConfigDocument),
    Dict(YcdDict),
    List(YcdList),
    YString(String),
    Bool(bool),
    Int(i64),
    Float(f64),
    #[default]
    Null,
}

impl<'py> IntoPyObject<'py> for YcdValueType {
    type Target = PyAny;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        match self {
            YcdValueType::Ycd(v) => v.into_bound_py_any(py),
            YcdValueType::Dict(v) => v.into_bound_py_any(py),
            YcdValueType::List(v) => v.into_bound_py_any(py),
            YcdValueType::YString(v) => v.into_bound_py_any(py),
            YcdValueType::Bool(v) => v.into_bound_py_any(py),
            YcdValueType::Int(v) => v.into_bound_py_any(py),
            YcdValueType::Float(v) => v.into_bound_py_any(py),
            YcdValueType::Null => Ok(py.None().into_bound(py)),
        }
    }
}

impl<'py> IntoPyObject<'py> for &YcdValueType {
    type Target = PyAny;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        match self {
            YcdValueType::Ycd(v) => v.into_bound_py_any(py),
            YcdValueType::Dict(v) => v.into_bound_py_any(py),
            YcdValueType::List(v) => v.into_bound_py_any(py),
            YcdValueType::YString(v) => v.into_bound_py_any(py),
            YcdValueType::Bool(v) => v.into_bound_py_any(py),
            YcdValueType::Int(v) => v.into_bound_py_any(py),
            YcdValueType::Float(v) => v.into_bound_py_any(py),
            YcdValueType::Null => Ok(py.None().into_bound(py)),
        }
    }
}

// only as a crutch! consider using ClonePyRef instead.
impl Clone for YcdValueType {
    fn clone(&self) -> Self {
        Python::attach(|py| self.clone_pyref(py))
    }
}

impl ClonePyRef for YcdValueType {
    fn clone_pyref(&self, py: Python) -> Self {
        match self {
            Self::Ycd(v) => Self::Ycd(v.clone_ref(py)),
            Self::Dict(v) => Self::Dict(v.clone_pyref(py)),
            Self::List(v) => Self::List(v.clone_pyref(py)),
            Self::YString(v) => Self::YString(v.clone()),
            Self::Bool(v) => Self::Bool(*v),
            Self::Int(v) => Self::Int(*v),
            Self::Float(v) => Self::Float(*v),
            Self::Null => Self::Null,
        }
    }
}

impl YcdValueType {
    pub(crate) fn unwrap_dict(self) -> YcdDict {
        if let YcdValueType::Dict(d) = self {
            d
        } else {
            panic!("Did not contain a dict.")
        }
    }
}

/// Same as YcdValueType but without any containing Ycd; for deserialization
#[derive(Serialize, Clone, Debug, Default)]
#[serde(untagged)]
pub(crate) enum SimpleYcdValueType {
    Dict(HashMap<String, SimpleYcdValueType>),
    List(Vec<SimpleYcdValueType>),
    YString(String),
    Bool(bool),
    Int(i64),
    Float(f64),
    #[default]
    Null,
    //CatchAll(Py<PyAny>), // This extraction never fails
}

// Not derived: serde reads untagged enums into a buffer before trying the variants, so an error
// found while doing that no longer has a position in the file.
impl<'de> Deserialize<'de> for SimpleYcdValueType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(SimpleYcdValueVisitor)
    }
}

struct SimpleYcdValueVisitor;

impl<'de> Visitor<'de> for SimpleYcdValueVisitor {
    type Value = SimpleYcdValueType;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "a dictionary, list, string, bool, int, float or null")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut dict = HashMap::new();
        while let Some(k) = map.next_key_seed(DictKey)? {
            dict.insert(k, map.next_value()?);
        }
        Ok(SimpleYcdValueType::Dict(dict))
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut list = Vec::new();
        while let Some(v) = seq.next_element()? {
            list.push(v);
        }
        Ok(SimpleYcdValueType::List(list))
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
        Ok(SimpleYcdValueType::YString(v.to_string()))
    }

    fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E> {
        Ok(SimpleYcdValueType::Bool(v))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E> {
        Ok(SimpleYcdValueType::Int(v))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E> {
        Ok(match i64::try_from(v) {
            Ok(v) => SimpleYcdValueType::Int(v),
            Err(_) => SimpleYcdValueType::Float(v as f64),
        })
    }

    fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E> {
        Ok(SimpleYcdValueType::Float(v))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(SimpleYcdValueType::Null)
    }
}

/// Reads a dictionary key. Reading it as a String directly would silently turn 80 into "80".
struct DictKey;

impl<'de> DeserializeSeed<'de> for DictKey {
    type Value = String;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(self)
    }
}

impl Visitor<'_> for DictKey {
    type Value = String;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "a string as key")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
        Ok(v.to_string())
    }
}

impl Display for YcdValueType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ycd(_) => write!(f, "<a document>"),
            Self::Dict(_) => write!(f, "<a dictionary>"),
            Self::List(_) => write!(f, "<a list>"),
            Self::YString(v) => write!(f, "{}", v),
            Self::Bool(v) => write!(f, "{}", v),
            Self::Int(v) => write!(f, "{}", v),
            Self::Float(v) => write!(f, "{}", v),
            Self::Null => write!(f, "<None>"),
        }
    }
}

impl Display for SimpleYcdValueType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dict(_) => write!(f, "<a dictionary>"),
            Self::List(_) => write!(f, "<a list>"),
            Self::YString(v) => write!(f, "{}", v),
            Self::Bool(v) => write!(f, "{}", v),
            Self::Int(v) => write!(f, "{}", v),
            Self::Float(v) => write!(f, "{}", v),
            Self::Null => write!(f, "<None>"),
        }
    }
}

impl<'py> FromPyObject<'_, 'py> for YcdValueType {
    type Error = PyErr;

    fn extract(v: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        if v.is_none() {
            return Ok(YcdValueType::Null);
        }
        match v.get_type().name()?.to_str()? {
            "dict" => {
                if let Ok(v) = <HashMap<String, YcdValueType>>::extract(v) {
                    return Ok(YcdValueType::Dict(v));
                }
            }
            "list" => {
                if let Ok(v) = <Vec<YcdValueType>>::extract(v) {
                    return Ok(YcdValueType::List(v));
                }
            }
            "str" => {
                if let Ok(v) = <String>::extract(v) {
                    return Ok(YcdValueType::YString(v));
                }
            }
            "int" => {
                if let Ok(v) = <i64>::extract(v) {
                    return Ok(YcdValueType::Int(v));
                }
            }
            "bool" => {
                if let Ok(v) = <bool>::extract(v) {
                    return Ok(YcdValueType::Bool(v));
                }
            }
            "float" => {
                if let Ok(v) = <f64>::extract(v) {
                    return Ok(YcdValueType::Float(v));
                }
            }
            &_ => { /* Go to fallback*/ }
        }
        // Fallback
        if let Ok(v) = v.extract::<Py<YamlConfigDocument>>() {
            Ok(YcdValueType::Ycd(v.into()))
        } else if let Ok(v) = <String>::extract(v) {
            Ok(YcdValueType::YString(v))
        } else if let Ok(v) = <i64>::extract(v) {
            Ok(YcdValueType::Int(v))
        } else if let Ok(v) = <f64>::extract(v) {
            Ok(YcdValueType::Float(v))
        } else if let Ok(v) = <bool>::extract(v) {
            Ok(YcdValueType::Bool(v))
        } else if let Ok(v) = <Vec<YcdValueType>>::extract(v) {
            Ok(YcdValueType::List(v))
        } else if let Ok(v) = <HashMap<String, YcdValueType>>::extract(v) {
            Ok(YcdValueType::Dict(v))
        } else {
            Err(exceptions::PyTypeError::new_err(format!(
                "Could not map type for {:?}",
                v
            )))
        }
    }
}

impl Serialize for PyYamlConfigDocument {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Python::attach(|py| serializer.collect_map(&self.0.borrow(py).doc))
    }
}

impl From<Py<YamlConfigDocument>> for PyYamlConfigDocument {
    fn from(v: Py<YamlConfigDocument>) -> Self {
        Self(v)
    }
}

impl From<PyYamlConfigDocument> for Py<YamlConfigDocument> {
    fn from(v: PyYamlConfigDocument) -> Self {
        v.0
    }
}

impl From<SimpleYcdValueType> for YcdValueType {
    fn from(e: SimpleYcdValueType) -> Self {
        match e {
            SimpleYcdValueType::Dict(v) => YcdValueType::Dict(
                v.into_iter()
                    .map(|(k, v)| (k, v.into()))
                    .collect::<YcdDict>(),
            ),
            SimpleYcdValueType::List(v) => {
                YcdValueType::List(v.into_iter().map(|x| x.into()).collect::<YcdList>())
            }
            SimpleYcdValueType::YString(v) => YcdValueType::YString(v),
            SimpleYcdValueType::Bool(v) => YcdValueType::Bool(v),
            SimpleYcdValueType::Int(v) => YcdValueType::Int(v),
            SimpleYcdValueType::Float(v) => YcdValueType::Float(v),
            SimpleYcdValueType::Null => YcdValueType::Null,
        }
    }
}

impl From<YcdValueType> for SimpleYcdValueType {
    fn from(e: YcdValueType) -> Self {
        match e {
            YcdValueType::Dict(v) => {
                SimpleYcdValueType::Dict(v.into_iter().map(|(k, v)| (k, v.into())).collect())
            }
            YcdValueType::List(v) => {
                SimpleYcdValueType::List(v.into_iter().map(|x| x.into()).collect())
            }
            YcdValueType::YString(v) => SimpleYcdValueType::YString(v),
            YcdValueType::Bool(v) => SimpleYcdValueType::Bool(v),
            YcdValueType::Int(v) => SimpleYcdValueType::Int(v),
            YcdValueType::Float(v) => SimpleYcdValueType::Float(v),
            _ => {
                panic!("Invalid unexpected internal conversion.")
            } // This should never happen.
        }
    }
}

impl From<YHashMap<String, SimpleYcdValueType>> for HashMap<String, YcdValueType> {
    fn from(h: YHashMap<String, SimpleYcdValueType>) -> Self {
        h.0.into_iter().map(|(k, v)| (k, v.into())).collect()
    }
}

#[inline]
pub(crate) fn pyany_to_simple_ycd(v: Bound<PyAny>) -> SimpleYcdValueType {
    if let Ok(v) = v.extract::<Bound<PyDict>>() {
        SimpleYcdValueType::from(v)
    } else if let Ok(v) = v.extract::<Bound<PyString>>() {
        SimpleYcdValueType::from(v)
    } else if let Ok(v) = v.extract::<Bound<PyInt>>() {
        SimpleYcdValueType::from(v)
    } else if let Ok(v) = v.extract::<Bound<PyFloat>>() {
        SimpleYcdValueType::from(v)
    } else if let Ok(v) = v.extract::<Bound<PyList>>() {
        SimpleYcdValueType::from(v)
    } else if let Ok(v) = v.extract::<Bound<PyBool>>() {
        SimpleYcdValueType::from(v)
    } else {
        // TODO: Support more?
        SimpleYcdValueType::Bool(false)
    }
}

impl From<Bound<'_, PyDict>> for SimpleYcdValueType {
    fn from(v: Bound<PyDict>) -> Self {
        SimpleYcdValueType::Dict(
            v.into_iter()
                .map(|(k, v)| (pyany_to_simple_ycd(k).to_string(), pyany_to_simple_ycd(v)))
                .collect(),
        )
    }
}

impl From<Bound<'_, PyString>> for SimpleYcdValueType {
    fn from(v: Bound<PyString>) -> Self {
        SimpleYcdValueType::YString(v.extract().unwrap())
    }
}

impl From<Bound<'_, PyInt>> for SimpleYcdValueType {
    fn from(v: Bound<PyInt>) -> Self {
        SimpleYcdValueType::Int(v.extract().unwrap())
    }
}

impl From<Bound<'_, PyFloat>> for SimpleYcdValueType {
    fn from(v: Bound<PyFloat>) -> Self {
        SimpleYcdValueType::Float(v.extract().unwrap())
    }
}

impl From<Bound<'_, PyList>> for SimpleYcdValueType {
    fn from(v: Bound<PyList>) -> Self {
        SimpleYcdValueType::List(v.into_iter().map(pyany_to_simple_ycd).collect())
    }
}

impl From<Bound<'_, PyBool>> for SimpleYcdValueType {
    fn from(v: Bound<PyBool>) -> Self {
        SimpleYcdValueType::Bool(v.is_true())
    }
}
