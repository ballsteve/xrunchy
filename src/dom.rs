/*! # WebNode
 * A binding of χrust's Node trait to DOM nodes.
 */
use std::cmp::Ordering;
use std::fmt;
use std::fmt::{Debug, Formatter};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::{Attr, Document, Element, Event, NamedNodeMap, Node, NodeList};

use xrust::item::{Node as ItemNode, NodeType};
use xrust::output::OutputDefinition;
use xrust::qname::QualifiedName;
use xrust::value::Value;
use xrust::xdmerror::{Error, ErrorKind};
use xrust::xmldecl::{XMLDecl, XMLDeclBuilder};

// A macro to provide `println!(..)`-style syntax for `console.log` logging.
macro_rules! log {
    ( $( $t:tt )* ) => {
        web_sys::console::log_1(&format!( $( $t )* ).into());
    }
}

#[derive(Clone)]
pub enum WebNode {
    Document(Document),
    Node(Node),
    Event(Event),
    Namespace(String, String), // (prefix, namespace-uri)
}

impl WebNode {
    pub fn node(&self) -> Option<Node> {
        match self {
            WebNode::Node(n) => Some(n.clone()),
            _ => None,
        }
    }
    pub fn new_document() -> Self {
        WebNode::Document(Document::new().expect("unable to create Document"))
    }
}

impl ItemNode for WebNode {
    type NodeIterator = Box<dyn Iterator<Item = WebNode>>;

    fn new_document() -> Self {
        WebNode::Document(Document::new().expect("unable to create Document"))
    }

    fn node_type(&self) -> NodeType {
        match self {
            WebNode::Document(_) => NodeType::Document,
            WebNode::Node(n) => match n.node_type() {
                1 => NodeType::Element,
                2 => NodeType::Attribute,
                3 => NodeType::Text,
                4 => NodeType::Text, // CDATA Section
                7 => NodeType::ProcessingInstruction,
                8 => NodeType::Comment,
                9 => NodeType::Document,
                10 => NodeType::Unknown,  // Document type
                11 => NodeType::Document, // Document fragment
                _ => NodeType::Unknown,
            },
            WebNode::Namespace(_, _) => NodeType::Namespace,
            WebNode::Event(_) => NodeType::Unknown,
        }
    }

    fn name(&self) -> Rc<QualifiedName> {
        match self {
            WebNode::Document(_) | WebNode::Event(_) => {
                Rc::new(QualifiedName::new(None, None, String::new()))
            }
            WebNode::Node(n) => Rc::new(QualifiedName::new(None, None, n.node_name())),
            WebNode::Namespace(p, _) => Rc::new(QualifiedName::new(None, None, p.clone())),
        }
    }
    fn value(&self) -> Rc<Value> {
        match self {
            WebNode::Document(_) | WebNode::Event(_) => Rc::new(Value::from("")),
            WebNode::Node(n) => n
                .text_content()
                .map_or(Rc::new(Value::from(String::new())), |v| {
                    Rc::new(Value::from(String::from(v)))
                }),
            WebNode::Namespace(_, u) => Rc::new(Value::from(u.clone())),
        }
    }
    fn get_id(&self) -> String {
        format!("{:#p}", self as *const Self)
    }
    fn to_string(&self) -> String {
        match self {
            WebNode::Document(_) | WebNode::Event(_) => String::new(),
            WebNode::Node(n) => n.text_content().map_or(String::new(), |v| v),
            WebNode::Namespace(_, _) => String::new(),
        }
    }
    fn to_xml(&self) -> String {
        String::from("to_xml() not yet implemented")
    }
    fn to_xml_with_options(&self, _: &OutputDefinition) -> String {
        String::from("to_xml_with_options() not yet implemented")
    }
    fn to_json(&self) -> String {
        String::from("to_json() not yet implemented")
    }
    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (WebNode::Node(n), WebNode::Node(m)) => n.is_same_node(Some(&m)),
            _ => false,
        }
    }
    fn is_attached(&self) -> bool {
        true
    }
    fn document_order(&self) -> Vec<usize> {
        vec![0 as usize]
    }
    fn cmp_document_order(&self, other: &Self) -> Ordering {
        match (self, other) {
            (WebNode::Node(n), WebNode::Node(m)) => match n.compare_document_position(m) {
                2 => Ordering::Less,
                4 => Ordering::Greater,
                _ => Ordering::Equal,
            },
            _ => Ordering::Equal,
        }
    }
    fn is_element(&self) -> bool {
        match self {
            WebNode::Node(n) => n.node_type() == 1,
            _ => false,
        }
    }
    // TODO: emulate the ItemNode structure by defining an Enum that contains
    // either a Node or a Document
    fn owner_document(&self) -> Self {
        match self {
            WebNode::Document(_) => self.clone(),
            WebNode::Node(n) => WebNode::Document(n.owner_document().unwrap()),
            WebNode::Namespace(_, _) | WebNode::Event(_) => {
                panic!("unable to resolve namespace or event to owner document")
            }
        }
    }
    fn child_iter(&self) -> Self::NodeIterator {
        Box::new(Children::new(self))
    }
    fn ancestor_iter(&self) -> Self::NodeIterator {
        Box::new(Ancestors::new(self))
    }
    fn descend_iter(&self) -> Self::NodeIterator {
        Box::new(Descendants::new(self))
    }
    fn next_iter(&self) -> Self::NodeIterator {
        Box::new(Next::new(self))
    }
    fn prev_iter(&self) -> Self::NodeIterator {
        Box::new(Previous::new(self))
    }
    fn attribute_iter(&self) -> Self::NodeIterator {
        Box::new(Attributes::new(self))
    }
    fn namespace_iter(&self) -> Self::NodeIterator {
        Box::new(Namespaces::new(self))
    }
    fn get_attribute(&self, name: &QualifiedName) -> Rc<Value> {
        match self {
            WebNode::Document(_) | WebNode::Namespace(_, _) | WebNode::Event(_) => {
                Rc::new(Value::from(""))
            }
            WebNode::Node(n) => match JsCast::dyn_into::<Element>(n.clone()) {
                Ok(e) => e
                    .get_attribute(name.to_string().as_str())
                    .map_or(Rc::new(Value::from("")), |a| Rc::new(Value::from(a))),
                Err(_) => Rc::new(Value::from("")),
            },
        }
    }
    fn get_attribute_node(&self, name: &QualifiedName) -> Option<Self> {
        match self {
            WebNode::Document(_) | WebNode::Namespace(_, _) | WebNode::Event(_) => None,
            WebNode::Node(n) => match JsCast::dyn_into::<Element>(n.clone()) {
                Ok(e) => match e.get_attribute_node(name.to_string().as_str()) {
                    Some(a) => match JsCast::dyn_into::<Node>(a) {
                        Ok(b) => Some(WebNode::Node(b)),
                        _ => None,
                    },
                    None => None,
                },
                Err(_) => None,
            },
        }
    }
    fn get_canonical(&self) -> Result<Self, Error> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            String::from("get_canonical not implemented"),
        ))
    }
    fn new_element(&self, qn: Rc<QualifiedName>) -> Result<Self, Error> {
        match self {
            WebNode::Document(d) => Ok(WebNode::Node(create_element(d.clone(), qn)?)),
            WebNode::Node(n) => Ok(WebNode::Node(create_element(
                n.owner_document().unwrap(),
                qn,
            )?)),
            WebNode::Namespace(_, _) => Err(Error::new(
                ErrorKind::TypeError,
                String::from("unable to create element based on namespace"),
            )),
            WebNode::Event(_) => Err(Error::new(
                ErrorKind::TypeError,
                String::from("unable to create element based on event"),
            )),
        }
    }
    fn new_text(&self, v: Rc<Value>) -> Result<Self, Error> {
        match self {
            WebNode::Document(d) => Ok(WebNode::Node(
                d.create_text_node(v.to_string().as_str()).into(),
            )),
            WebNode::Node(n) => Ok(WebNode::Node(
                n.owner_document()
                    .unwrap()
                    .create_text_node(v.to_string().as_str())
                    .into(),
            )),
            WebNode::Namespace(_, _) => Err(Error::new(
                ErrorKind::TypeError,
                String::from("unable to create text based on namespace"),
            )),
            WebNode::Event(_) => Err(Error::new(
                ErrorKind::TypeError,
                String::from("unable to create text based on event"),
            )),
        }
    }
    fn new_attribute(&self, qn: Rc<QualifiedName>, v: Rc<Value>) -> Result<Self, Error> {
        let at = match self {
            WebNode::Document(d) => create_attribute(d.clone(), qn)?,
            WebNode::Node(n) => create_attribute(n.owner_document().unwrap(), qn)?,
            WebNode::Namespace(_, _) | WebNode::Event(_) => panic!("unable to create attribute"),
        };
        at.set_value(v.to_string().as_str());
        Ok(WebNode::Node(at.into()))
    }
    fn new_comment(&self, _: Rc<Value>) -> Result<Self, Error> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "new_comment not implemented",
        ))
    }
    fn new_processing_instruction(
        &self,
        _: Rc<QualifiedName>,
        _: Rc<Value>,
    ) -> Result<Self, Error> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "new_p_i not implemented",
        ))
    }
    fn new_namespace(&self, _ns: Rc<Value>, _prefix: Option<Rc<Value>>) -> Result<Self, Error> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "new_ns not implemented",
        ))
    }
    fn push(&mut self, n: Self) -> Result<(), Error> {
        match (self, n.clone()) {
            (WebNode::Document(d), WebNode::Document(_)) => {
                // Move each child of the source document
                n.child_iter().for_each(|s| {
                    if let WebNode::Node(t) = s {
                        d.append_with_node_1(&t).expect("unable to move node")
                    } else {
                        // shouldn't happen
                    }
                });
                Ok(())
            }
            (WebNode::Document(d), WebNode::Node(s)) => {
                d.append_with_node_1(&s).map(|_| ()).map_err(|e| {
                    Error::new(
                        ErrorKind::Unknown,
                        e.as_string()
                            .map_or(String::from("unspecified JavaScript error"), |s| s),
                    )
                })
            }
            (WebNode::Node(p), WebNode::Document(_)) => {
                // Move each child of the source document
                n.child_iter().for_each(|s| {
                    if let WebNode::Node(t) = s {
                        p.append_child(&t).expect("unable to move node");
                    } else {
                        // shouldn't happen
                    }
                });
                Ok(())
            }
            (WebNode::Node(p), WebNode::Node(s)) => p.append_child(&s).map(|_| ()).map_err(|e| {
                Error::new(
                    ErrorKind::Unknown,
                    e.as_string()
                        .map_or(String::from("unspecified JavaScript error"), |s| s),
                )
            }),
            _ => Err(Error::new(
                ErrorKind::TypeError,
                "unable to push to namespace".to_string(),
            )),
        }
    }
    fn pop(&mut self) -> Result<(), Error> {
        match &self {
            WebNode::Node(n) => {
                let parent: Node;
                if let Some(WebNode::Node(p)) = self.clone().parent() {
                    parent = p.clone();
                } else {
                    return Err(Error::new(
                        ErrorKind::Unknown,
                        String::from("unable to find parent"),
                    ));
                }
                parent.remove_child(&n).map_err(|e| {
                    Error::new(
                        ErrorKind::Unknown,
                        e.as_string()
                            .map_or(String::from("unspecified JavaScript error"), |s| s),
                    )
                })?;
                Ok(())
            }
            _ => Err(Error::new(
                ErrorKind::Unknown,
                String::from("cannot remove document"),
            )),
        }
    }
    fn insert_before(&mut self, _: Self) -> Result<(), Error> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            String::from("insert_before not implemented"),
        ))
    }
    fn add_attribute(&self, at: Self) -> Result<(), Error> {
        // self must be an element, at must be an attribute
        match self {
            WebNode::Node(n) => match JsCast::dyn_into::<Element>(n.clone()) {
                Ok(e) => match at {
                    WebNode::Node(ref a) => match JsCast::dyn_into::<Attr>(a.clone()) {
                        Ok(b) => {
                            if let Err(e) = e.set_attribute_node(&b) {
                                log!("unable to add attribute");
                                log!("{}", e.as_string().map_or("no info".to_string(), |s| s));
                            }
                            Ok(())
                        }
                        Err(_) => Err(Error::new(
                            ErrorKind::Unknown,
                            String::from("not an attribute"),
                        )),
                    },
                    _ => Err(Error::new(
                        ErrorKind::Unknown,
                        String::from("not an attribute"),
                    )),
                },
                Err(_) => Err(Error::new(
                    ErrorKind::Unknown,
                    String::from("not an element"),
                )),
            },
            WebNode::Document(_) => Err(Error::new(
                ErrorKind::Unknown,
                String::from("cannot add an attribute to a document"),
            )),
            _ => Err(Error::new(
                ErrorKind::Unknown,
                String::from("cannot add attribute"),
            )),
        }
    }
    fn add_namespace(&self, _ns: Self) -> Result<(), Error> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "add_namespace not implemented",
        ))
    }
    fn shallow_copy(&self) -> Result<Self, Error> {
        match self {
            WebNode::Document(_) => Ok(WebNode::Document(
                Document::new().expect("unable to create Document"),
            )),
            WebNode::Node(n) => {
                match n.node_type() {
                    1 => self.new_element(self.name()),
                    2 => self.new_attribute(self.name(), self.value()),
                    3 => self.new_text(self.value()),
                    4 => self.new_text(self.value()), // CDATA Section
                    7 => self.new_processing_instruction(self.name(), self.value()),
                    8 => self.new_comment(self.value()),
                    9 => Ok(WebNode::Document(
                        Document::new().expect("unable to create Document"),
                    )),
                    10 => Ok(WebNode::Document(
                        Document::new().expect("unable to create Document"),
                    )), // Document type
                    11 => Ok(WebNode::Document(
                        Document::new().expect("unable to create Document"),
                    )), // Document fragment
                    _ => Err(Error::new(
                        ErrorKind::NotImplemented,
                        "shallow_copy not implemented for unknown node type",
                    )),
                }
            }
            WebNode::Event(_e) => Err(Error::new(
                ErrorKind::NotImplemented,
                "shallow_copy not implemented for events",
            )),
            WebNode::Namespace(prefix, nsuri) => {
                Ok(WebNode::Namespace(prefix.clone(), nsuri.clone()))
            }
        }
    }
    fn deep_copy(&self) -> Result<Self, Error> {
        let mut new = self.shallow_copy()?;
        self.attribute_iter().try_for_each(|a| {
            new.add_attribute(a.deep_copy()?)?;
            Ok(())
        })?;
        self.child_iter().try_for_each(|c| {
            new.push(c.deep_copy()?)?;
            Ok(())
        })?;
        Ok(new)
    }
    fn xmldecl(&self) -> XMLDecl {
        XMLDeclBuilder::new().build()
    }
    fn set_xmldecl(&mut self, _: XMLDecl) -> Result<(), Error> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "set_xmldecl not implemented",
        ))
    }
    fn is_id(&self) -> bool {
        false
    }
    fn is_idrefs(&self) -> bool {
        false
    }
    fn get_dtd(&self) -> Option<xrust::xmldecl::DTD> {
        None
    }
    fn set_dtd(&self, _: xrust::xmldecl::DTD) -> Result<(), Error> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "set_dtd not implemented",
        ))
    }
    fn validate(
        &self,
        _: xrust::validators::Schema,
    ) -> Result<(), xrust::validators::ValidationError> {
        Ok(())
    }
}

// Not yet implemented
impl PartialEq for WebNode {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

impl Debug for WebNode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            WebNode::Document(_d) => write!(f, "Document"),
            WebNode::Node(n) => match n.node_type() {
                1 => write!(f, "Element {}", n.node_name()),
                2 => write!(
                    f,
                    "Attribute {} ({})",
                    n.node_name(),
                    n.node_value().map_or("--no value--".to_string(), |v| v)
                ),
                3 => write!(
                    f,
                    "Text \"{}\"",
                    n.node_value().map_or("--no value--".to_string(), |v| v)
                ),
                4 => write!(
                    f,
                    "Text (CDATA) \"{}\"",
                    n.node_value().map_or("--no value--".to_string(), |v| v)
                ),
                7 => write!(f, "PI {}", n.node_name()),
                8 => write!(
                    f,
                    "Comment \"{}\"",
                    n.node_value().map_or("--no value--".to_string(), |v| v)
                ),
                9 => write!(f, "Document"),
                _ => write!(f, "Unknown"),
            },
            WebNode::Namespace(p, u) => write!(f, "Namespace {}:{}", p, u),
            WebNode::Event(e) => write!(f, "Event {}", e.to_string()),
        }
    }
}

fn create_element(d: Document, qn: Rc<QualifiedName>) -> Result<Node, Error> {
    match qn.namespace_uri() {
        Some(u) => d
            .create_element_ns(Some(u.to_string().as_str()), qn.to_string().as_str())
            .map(|e| e.into())
            .map_err(|e| {
                Error::new(
                    ErrorKind::Unknown,
                    e.as_string()
                        .map_or(String::from("unspecified JavaScript error"), |s| s),
                )
            }),
        None => d
            .create_element(qn.localname().to_string().as_str())
            .map(|e| e.into())
            .map_err(|e| {
                Error::new(
                    ErrorKind::Unknown,
                    e.as_string()
                        .map_or(String::from("unspecified JavaScript error"), |s| s),
                )
            }),
    }
}

fn create_attribute(d: Document, qn: Rc<QualifiedName>) -> Result<Attr, Error> {
    match qn.namespace_uri() {
        Some(u) => d
            .create_attribute_ns(Some(u.to_string().as_str()), qn.to_string().as_str())
            .map_err(|e| {
                Error::new(
                    ErrorKind::Unknown,
                    e.as_string()
                        .map_or(String::from("unspecified JavaScript error"), |s| s),
                )
            }),
        None => d
            .create_attribute(qn.localname().to_string().as_str())
            .map_err(|e| {
                Error::new(
                    ErrorKind::Unknown,
                    e.as_string()
                        .map_or(String::from("unspecified JavaScript error"), |s| s),
                )
            }),
    }
}

/// web_sys doesn't provide access to XML Namespace declarations.
/// Namespace declarations are just normal attributes.
// See xrust smite module for original implementation.
pub struct Namespaces {
    //	in_scope: Vec<Option<Rc<Value>>>,
    cur_element: WebNode,
    ancestor_it: Box<dyn Iterator<Item = WebNode>>,
    att_it: Option<Box<dyn Iterator<Item = WebNode>>>,
    //att_idx: Option<u32>,
}
impl Namespaces {
    pub fn new(wn: &WebNode) -> Self {
        match wn.node_type() {
            NodeType::Element | NodeType::Document => Namespaces {
                //in_scope: vec![],
                cur_element: wn.clone(),
                ancestor_it: wn.clone().ancestor_iter(),
                att_it: None,
                //att_idx: None,
            },
            _ => Namespaces {
                //in_scope: vec![],
                cur_element: wn.clone().parent().unwrap(),
                ancestor_it: wn.clone().parent().unwrap().ancestor_iter(),
                att_it: None,
                //att_idx: None,
            },
        }
    }
}
/// Returns (prefix, namespace-uri)
impl Iterator for Namespaces {
    type Item = WebNode;

    fn next(&mut self) -> Option<Self::Item> {
        find_ns(self)
    }
}
fn find_ns(nn: &mut Namespaces) -> Option<WebNode> {
    if nn.cur_element.node_type() == NodeType::Element {
        if nn.att_it.is_some() {
            // Iterating through the current element's attributes
            let mut attiter = nn.att_it.take().unwrap();
            match attiter.next() {
                Some(a) => {
                    // Does this look like a namespace declaration?
                    let atname = a.name().to_string();
                    let attok: Vec<&str> = atname.split(':').collect();
                    if attok.len() == 2 && attok[0] == "xmlns" {
                        // Looks like a namespace declaration
                        nn.att_it = Some(attiter);
                        Some(WebNode::Namespace(
                            attok[1].to_string(),
                            a.value().to_string(),
                        ))
                    } else {
                        // Some other attribute - ignore it
                        nn.att_it = Some(attiter);
                        find_ns(nn)
                    }
                }
                None => {
                    // Move to the parent
                    nn.att_it = None;
                    match nn.ancestor_it.next() {
                        Some(c) => {
                            nn.cur_element = c;
                            find_ns(nn)
                        }
                        None => None,
                    }
                }
            }
        } else {
            // Haven't looked at this element's attributes yet
            nn.att_it = Some(nn.cur_element.attribute_iter());
            find_ns(nn)
        }
    } else {
        None
    }
}

pub struct Attributes {
    map: Option<NamedNodeMap>,
    i: u32,
}
impl Attributes {
    pub fn new(cur: &WebNode) -> Self {
        match cur {
            WebNode::Document(_) | WebNode::Namespace(_, _) | WebNode::Event(_) => {
                Attributes { map: None, i: 0 }
            }
            WebNode::Node(n) => match JsCast::dyn_into::<Element>(n.clone()) {
                Ok(e) => Attributes {
                    map: Some(e.attributes()),
                    i: 0,
                },
                Err(_) => Attributes { map: None, i: 0 },
            },
        }
    }
}

impl Iterator for Attributes {
    type Item = WebNode;

    fn next(&mut self) -> Option<Self::Item> {
        match &self.map {
            Some(nm) => match nm.item(self.i) {
                Some(a) => {
                    self.i += 1;
                    Some(WebNode::Node(a.into()))
                }
                None => None,
            },
            None => None,
        }
    }
}

pub struct Next(Option<Node>);
impl Next {
    pub fn new(cur: &WebNode) -> Self {
        match cur {
            WebNode::Document(_) | WebNode::Namespace(_, _) | WebNode::Event(_) => Next(None),
            WebNode::Node(n) => Next(Some(n.clone())),
        }
    }
}

impl Iterator for Next {
    type Item = WebNode;

    fn next(&mut self) -> Option<Self::Item> {
        match &self.0 {
            None => None,
            Some(n) => match n.next_sibling() {
                Some(n) => {
                    self.0 = Some(n.clone());
                    Some(WebNode::Node(n))
                }
                None => None,
            },
        }
    }
}

pub struct Previous(Option<Node>);
impl Previous {
    pub fn new(cur: &WebNode) -> Self {
        match cur {
            WebNode::Document(_) | WebNode::Namespace(_, _) | WebNode::Event(_) => Previous(None),
            WebNode::Node(n) => Previous(Some(n.clone())),
        }
    }
}

impl Iterator for Previous {
    type Item = WebNode;

    fn next(&mut self) -> Option<Self::Item> {
        match &self.0 {
            None => None,
            Some(n) => match n.previous_sibling() {
                Some(n) => {
                    self.0 = Some(n.clone());
                    Some(WebNode::Node(n))
                }
                None => None,
            },
        }
    }
}

pub struct Ancestors(Option<Node>);
impl Ancestors {
    pub fn new(cur: &WebNode) -> Self {
        match cur {
            WebNode::Document(_) | WebNode::Namespace(_, _) | WebNode::Event(_) => Ancestors(None),
            WebNode::Node(n) => Ancestors(Some(n.clone())),
        }
    }
}

impl Iterator for Ancestors {
    type Item = WebNode;

    fn next(&mut self) -> Option<Self::Item> {
        match &self.0 {
            None => None,
            Some(n) => match n.parent_node() {
                Some(n) => {
                    self.0 = Some(n.clone());
                    Some(WebNode::Node(n))
                }
                None => None,
            },
        }
    }
}

pub struct Children {
    e: Option<Node>,
    nl: Option<NodeList>,
    i: u32,
}

// The Node list is live, so this will go awry if the node list changes during the iteration
impl Children {
    pub fn new(parent: &WebNode) -> Self {
        match parent {
            WebNode::Document(d) => Children {
                e: Some(d.document_element().unwrap().into()),
                nl: None,
                i: 0,
            },
            WebNode::Node(n) => Children {
                e: None,
                nl: Some(n.child_nodes()),
                i: 0,
            },
            WebNode::Namespace(_, _) | WebNode::Event(_) => Children {
                e: None,
                nl: None,
                i: 0,
            },
        }
    }
}

impl Iterator for Children {
    type Item = WebNode;

    fn next(&mut self) -> Option<Self::Item> {
        match &self.e {
            Some(f) => {
                if self.i == 0 {
                    self.i += 1;
                    Some(WebNode::Node(f.clone()))
                } else {
                    None
                }
            }
            None => match self.nl.as_ref().unwrap().get(self.i) {
                Some(n) => {
                    self.i += 1;
                    Some(WebNode::Node(n))
                }
                None => None,
            },
        }
    }
}

// This implementation eagerly constructs a list of nodes to traverse.
// A better approach would be to lazily traverse the descendants.
pub struct Descendants {
    v: Vec<WebNode>,
    cur: usize,
}

impl Descendants {
    pub fn new(parent: &WebNode) -> Self {
        Descendants {
            v: parent.child_iter().fold(vec![], |mut acc, c| {
                let mut d = descendant_add(&c);
                acc.append(&mut d);
                acc
            }),
            cur: 0,
        }
    }
}

fn descendant_add(n: &WebNode) -> Vec<WebNode> {
    let mut result = vec![n.clone()];
    n.child_iter().for_each(|c| {
        let mut l = descendant_add(&c);
        result.append(&mut l);
    });
    result
}

impl Iterator for Descendants {
    type Item = WebNode;

    fn next(&mut self) -> Option<Self::Item> {
        match self.v.get(self.cur) {
            Some(n) => {
                self.cur += 1;
                Some(n.clone())
            }
            None => None,
        }
    }
}
