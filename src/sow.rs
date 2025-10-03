/*! # SmiteOrWeb
 * Allows xrust to use both SmiteNodes and WebNodes.
 */

use crate::dom::WebNode;
use std::cmp::Ordering;
use std::rc::Rc;
use xrust::item::{Node, NodeType};
use xrust::output::OutputDefinition;
use xrust::qname::QualifiedName;
use xrust::trees::smite::RNode as SmiteNode;
use xrust::validators::{Schema, ValidationError};
use xrust::value::Value;
use xrust::xdmerror::{Error, ErrorKind};
use xrust::xmldecl::{DTD, XMLDecl};

// A macro to provide `println!(..)`-style syntax for `console.log` logging.
/*macro_rules! log {
    ( $( $t:tt )* ) => {
        web_sys::console::log_1(&format!( $( $t )* ).into());
    }
}*/

#[derive(Debug, Clone)]
pub enum SmiteOrWeb {
    Smite(SmiteNode),
    Web(WebNode),
}

impl SmiteOrWeb {
    pub fn smite(n: SmiteNode) -> Self {
        SmiteOrWeb::Smite(n)
    }
    pub fn web(w: WebNode) -> Self {
        SmiteOrWeb::Web(w)
    }
}

impl Node for SmiteOrWeb {
    type NodeIterator = Box<dyn Iterator<Item = SmiteOrWeb>>;

    fn new_document() -> Self {
        panic!("use SmiteOrWeb::smite() or SmiteOrWeb::web()")
    }
    fn node_type(&self) -> NodeType {
        match self {
            SmiteOrWeb::Smite(n) => n.node_type(),
            SmiteOrWeb::Web(n) => n.node_type(),
        }
    }
    fn name(&self) -> Rc<QualifiedName> {
        match self {
            SmiteOrWeb::Smite(n) => n.name(),
            SmiteOrWeb::Web(n) => n.name(),
        }
    }
    fn value(&self) -> Rc<Value> {
        match self {
            SmiteOrWeb::Smite(n) => n.value(),
            SmiteOrWeb::Web(n) => n.value(),
        }
    }
    fn get_id(&self) -> String {
        match self {
            SmiteOrWeb::Smite(n) => n.get_id(),
            SmiteOrWeb::Web(n) => n.get_id(),
        }
    }
    fn to_string(&self) -> String {
        match self {
            SmiteOrWeb::Smite(n) => n.to_string(),
            SmiteOrWeb::Web(n) => n.to_string(),
        }
    }
    fn to_xml(&self) -> String {
        match self {
            SmiteOrWeb::Smite(n) => n.to_xml(),
            SmiteOrWeb::Web(n) => n.to_xml(),
        }
    }
    fn to_xml_with_options(&self, od: &OutputDefinition) -> String {
        match self {
            SmiteOrWeb::Smite(n) => n.to_xml_with_options(od),
            SmiteOrWeb::Web(n) => n.to_xml_with_options(od),
        }
    }
    fn to_json(&self) -> String {
        match self {
            SmiteOrWeb::Smite(n) => n.to_json(),
            SmiteOrWeb::Web(n) => n.to_json(),
        }
    }
    fn is_attached(&self) -> bool {
        match self {
            SmiteOrWeb::Smite(n) => n.is_attached(),
            SmiteOrWeb::Web(n) => n.is_attached(),
        }
    }
    fn is_same(&self, other: &Self) -> bool {
        match self {
            SmiteOrWeb::Smite(n) => match other {
                SmiteOrWeb::Smite(m) => n.is_same(m),
                _ => false,
            },
            SmiteOrWeb::Web(w) => match other {
                SmiteOrWeb::Web(u) => w.is_same(u),
                _ => false,
            },
        }
    }
    fn document_order(&self) -> Vec<usize> {
        match self {
            SmiteOrWeb::Smite(n) => n.document_order(),
            SmiteOrWeb::Web(n) => n.document_order(),
        }
    }
    fn cmp_document_order(&self, other: &Self) -> Ordering {
        match self {
            SmiteOrWeb::Smite(n) => match other {
                SmiteOrWeb::Smite(m) => n.cmp_document_order(m),
                _ => Ordering::Less, // really undefined
            },
            SmiteOrWeb::Web(w) => match other {
                SmiteOrWeb::Web(u) => w.cmp_document_order(u),
                _ => Ordering::Less, // really undefined
            },
        }
    }
    fn is_element(&self) -> bool {
        match self {
            SmiteOrWeb::Smite(n) => n.is_element(),
            SmiteOrWeb::Web(n) => n.is_element(),
        }
    }
    fn child_iter(&self) -> Self::NodeIterator {
        match self {
            SmiteOrWeb::Smite(n) => Box::new(ChildrenSmite::new(n.clone())),
            SmiteOrWeb::Web(n) => Box::new(ChildrenWeb::new(n.clone())),
        }
    }
    fn namespace_iter(&self) -> Self::NodeIterator {
        match self {
            SmiteOrWeb::Smite(n) => Box::new(NamespaceSmite::new(n.clone())),
            SmiteOrWeb::Web(n) => Box::new(NamespaceWeb::new(n.clone())),
        }
    }
    fn ancestor_iter(&self) -> Self::NodeIterator {
        match self {
            SmiteOrWeb::Smite(n) => Box::new(AncestorSmite::new(n.clone())),
            SmiteOrWeb::Web(n) => Box::new(AncestorWeb::new(n.clone())),
        }
    }
    fn descend_iter(&self) -> Self::NodeIterator {
        match self {
            SmiteOrWeb::Smite(n) => Box::new(DescendSmite::new(n.clone())),
            SmiteOrWeb::Web(n) => Box::new(DescendWeb::new(n.clone())),
        }
    }
    fn next_iter(&self) -> Self::NodeIterator {
        match self {
            SmiteOrWeb::Smite(n) => Box::new(NextSmite::new(n.clone())),
            SmiteOrWeb::Web(n) => Box::new(NextWeb::new(n.clone())),
        }
    }
    fn prev_iter(&self) -> Self::NodeIterator {
        match self {
            SmiteOrWeb::Smite(n) => Box::new(PrevSmite::new(n.clone())),
            SmiteOrWeb::Web(n) => Box::new(PrevWeb::new(n.clone())),
        }
    }
    fn attribute_iter(&self) -> Self::NodeIterator {
        match self {
            SmiteOrWeb::Smite(n) => Box::new(AttributeSmite::new(n.clone())),
            SmiteOrWeb::Web(n) => Box::new(AttributeWeb::new(n.clone())),
        }
    }
    fn get_attribute(&self, a: &QualifiedName) -> Rc<Value> {
        match self {
            SmiteOrWeb::Smite(n) => n.get_attribute(a),
            SmiteOrWeb::Web(n) => n.get_attribute(a),
        }
    }
    fn get_attribute_node(&self, a: &QualifiedName) -> Option<Self> {
        match self {
            SmiteOrWeb::Smite(n) => n.get_attribute_node(a).map(|n| SmiteOrWeb::Smite(n)),
            SmiteOrWeb::Web(n) => n.get_attribute_node(a).map(|n| SmiteOrWeb::Web(n)),
        }
    }
    fn owner_document(&self) -> Self {
        match self {
            SmiteOrWeb::Smite(n) => SmiteOrWeb::Smite(n.owner_document()),
            SmiteOrWeb::Web(n) => SmiteOrWeb::Web(n.owner_document()),
        }
    }
    fn get_canonical(&self) -> Result<Self, Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.get_canonical().map(|n| SmiteOrWeb::Smite(n)),
            SmiteOrWeb::Web(n) => n.get_canonical().map(|n| SmiteOrWeb::Web(n)),
        }
    }
    fn new_element(&self, qn: Rc<QualifiedName>) -> Result<Self, Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.new_element(qn).map(|n| SmiteOrWeb::Smite(n)),
            SmiteOrWeb::Web(n) => n.new_element(qn).map(|n| SmiteOrWeb::Web(n)),
        }
    }
    fn new_text(&self, v: Rc<Value>) -> Result<Self, Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.new_text(v).map(|n| SmiteOrWeb::Smite(n)),
            SmiteOrWeb::Web(n) => n.new_text(v).map(|n| SmiteOrWeb::Web(n)),
        }
    }
    fn new_attribute(&self, qn: Rc<QualifiedName>, v: Rc<Value>) -> Result<Self, Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.new_attribute(qn, v).map(|n| SmiteOrWeb::Smite(n)),
            SmiteOrWeb::Web(n) => n.new_attribute(qn, v).map(|n| SmiteOrWeb::Web(n)),
        }
    }
    fn new_comment(&self, v: Rc<Value>) -> Result<Self, Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.new_comment(v).map(|n| SmiteOrWeb::Smite(n)),
            SmiteOrWeb::Web(n) => n.new_comment(v).map(|n| SmiteOrWeb::Web(n)),
        }
    }
    fn new_processing_instruction(
        &self,
        qn: Rc<QualifiedName>,
        v: Rc<Value>,
    ) -> Result<Self, Error> {
        match self {
            SmiteOrWeb::Smite(n) => n
                .new_processing_instruction(qn, v)
                .map(|n| SmiteOrWeb::Smite(n)),
            SmiteOrWeb::Web(n) => n
                .new_processing_instruction(qn, v)
                .map(|n| SmiteOrWeb::Web(n)),
        }
    }
    fn new_namespace(&self, ns: Rc<Value>, prefix: Option<Rc<Value>>) -> Result<Self, Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.new_namespace(ns, prefix).map(|n| SmiteOrWeb::Smite(n)),
            SmiteOrWeb::Web(n) => n.new_namespace(ns, prefix).map(|n| SmiteOrWeb::Web(n)),
        }
    }
    fn push(&mut self, n: Self) -> Result<(), Error> {
        match (self, n) {
            (SmiteOrWeb::Smite(t), SmiteOrWeb::Smite(m)) => t.push(m),
            (SmiteOrWeb::Web(t), SmiteOrWeb::Web(m)) => t.push(m),
            (SmiteOrWeb::Smite(_t), SmiteOrWeb::Web(_m)) => Err(Error::new(
                ErrorKind::MixedTypes,
                "unable to push Web node to a Smite tree",
            )),
            (SmiteOrWeb::Web(t), SmiteOrWeb::Smite(m)) => {
                let _ = smite_to_web(m, t.clone()).map_or(Ok(()), |w| t.push(w));
                Ok(())
            } /*Err(Error::new(
                  ErrorKind::MixedTypes,
                  "unable to push Smite node to a Web tree",
              )),*/
        }
    }
    fn pop(&mut self) -> Result<(), Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.pop(),
            SmiteOrWeb::Web(n) => n.pop(),
        }
    }
    fn insert_before(&mut self, n: Self) -> Result<(), Error> {
        match (self, n) {
            (SmiteOrWeb::Smite(t), SmiteOrWeb::Smite(m)) => t.insert_before(m),
            (SmiteOrWeb::Web(t), Self::Web(m)) => t.insert_before(m),
            _ => Err(Error::new(
                ErrorKind::MixedTypes,
                "unable to mix Smite and Web nodes",
            )),
        }
    }
    fn add_attribute(&self, a: Self) -> Result<(), Error> {
        match (self, a) {
            (SmiteOrWeb::Smite(n), SmiteOrWeb::Smite(b)) => n.add_attribute(b),
            (SmiteOrWeb::Web(n), SmiteOrWeb::Web(b)) => n.add_attribute(b),
            _ => Err(Error::new(
                xrust::ErrorKind::MixedTypes,
                "unable to mix Smite and Web nodes",
            )),
        }
    }
    fn shallow_copy(&self) -> Result<Self, Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.shallow_copy().map(|m| SmiteOrWeb::Smite(m)),
            SmiteOrWeb::Web(n) => n.shallow_copy().map(|m| SmiteOrWeb::Web(m)),
        }
    }
    fn deep_copy(&self) -> Result<Self, Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.deep_copy().map(|m| SmiteOrWeb::Smite(m)),
            SmiteOrWeb::Web(n) => n.deep_copy().map(|m| SmiteOrWeb::Web(m)),
        }
    }
    fn xmldecl(&self) -> XMLDecl {
        match self {
            SmiteOrWeb::Smite(n) => n.xmldecl(),
            SmiteOrWeb::Web(n) => n.xmldecl(),
        }
    }
    fn set_xmldecl(&mut self, x: XMLDecl) -> Result<(), Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.set_xmldecl(x),
            SmiteOrWeb::Web(n) => n.set_xmldecl(x),
        }
    }

    fn add_namespace(&self, ns: Self) -> Result<(), Error> {
        match (self, ns) {
            (SmiteOrWeb::Smite(n), SmiteOrWeb::Smite(m)) => n.add_namespace(m),
            (SmiteOrWeb::Web(n), SmiteOrWeb::Web(m)) => n.add_namespace(m),
            _ => Err(Error::new(
                ErrorKind::MixedTypes,
                "unable to mix Smite and Web nodes",
            )),
        }
    }

    fn is_id(&self) -> bool {
        match self {
            SmiteOrWeb::Smite(n) => n.is_id(),
            SmiteOrWeb::Web(n) => n.is_id(),
        }
    }

    fn is_idrefs(&self) -> bool {
        match self {
            SmiteOrWeb::Smite(n) => n.is_idrefs(),
            SmiteOrWeb::Web(n) => n.is_idrefs(),
        }
    }
    fn get_dtd(&self) -> Option<DTD> {
        match self {
            SmiteOrWeb::Smite(n) => n.get_dtd(),
            SmiteOrWeb::Web(n) => n.get_dtd(),
        }
    }
    fn set_dtd(&self, dtd: DTD) -> Result<(), Error> {
        match self {
            SmiteOrWeb::Smite(n) => n.set_dtd(dtd),
            SmiteOrWeb::Web(n) => n.set_dtd(dtd),
        }
    }

    fn validate(&self, sch: Schema) -> Result<(), ValidationError> {
        match self {
            SmiteOrWeb::Smite(n) => n.validate(sch),
            SmiteOrWeb::Web(n) => n.validate(sch),
        }
    }
}

// Like deep-copy, but from one tree implementation to the other
fn smite_to_web(sm: SmiteNode, w: WebNode) -> Option<WebNode> {
    match sm.node_type() {
        NodeType::Document => Some(WebNode::new_document()),
        NodeType::Element => {
            let mut new = w.new_element(sm.name()).expect("unable to create element");
            sm.attribute_iter().for_each(|a| {
                let att = w
                    .new_attribute(a.name(), a.value())
                    .expect("unable to create attribute");
                new.add_attribute(att).expect("unable to add attribute");
            });
            sm.child_iter().for_each(|c| {
                if let Some(child) = smite_to_web(c, w.clone()) {
                    new.push(child).expect("unable to add node")
                }
            });
            Some(new)
        }
        NodeType::Text => Some(w.new_text(sm.value()).expect("unable to create text node")),
        NodeType::Comment => Some(
            w.new_comment(sm.value())
                .expect("unable to create comment node"),
        ),
        _ => None,
    }
}

impl PartialEq for SmiteOrWeb {
    fn eq(&self, other: &Self) -> bool {
        match self {
            SmiteOrWeb::Smite(n) => match other {
                SmiteOrWeb::Smite(m) => n == m,
                _ => false,
            },
            SmiteOrWeb::Web(w) => match other {
                SmiteOrWeb::Web(u) => w == u,
                _ => false,
            },
        }
    }
}

struct ChildrenSmite {
    it: Box<dyn Iterator<Item = SmiteNode>>,
}

impl ChildrenSmite {
    fn new(n: SmiteNode) -> Self {
        ChildrenSmite { it: n.child_iter() }
    }
}

impl Iterator for ChildrenSmite {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|n| SmiteOrWeb::Smite(n))
    }
}
struct ChildrenWeb {
    it: Box<dyn Iterator<Item = WebNode>>,
}

impl ChildrenWeb {
    fn new(n: WebNode) -> Self {
        ChildrenWeb { it: n.child_iter() }
    }
}

impl Iterator for ChildrenWeb {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|w| SmiteOrWeb::Web(w))
    }
}

struct NamespaceSmite {
    it: Box<dyn Iterator<Item = SmiteNode>>,
}

impl NamespaceSmite {
    fn new(n: SmiteNode) -> Self {
        NamespaceSmite {
            it: n.namespace_iter(),
        }
    }
}

impl Iterator for NamespaceSmite {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|n| SmiteOrWeb::Smite(n))
    }
}
struct NamespaceWeb {
    it: Box<dyn Iterator<Item = WebNode>>,
}

impl NamespaceWeb {
    fn new(n: WebNode) -> Self {
        NamespaceWeb { it: n.child_iter() }
    }
}

impl Iterator for NamespaceWeb {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|w| SmiteOrWeb::Web(w))
    }
}

struct AncestorSmite {
    it: Box<dyn Iterator<Item = SmiteNode>>,
}

impl AncestorSmite {
    fn new(n: SmiteNode) -> Self {
        AncestorSmite {
            it: n.ancestor_iter(),
        }
    }
}

impl Iterator for AncestorSmite {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|n| SmiteOrWeb::Smite(n))
    }
}
struct AncestorWeb {
    it: Box<dyn Iterator<Item = WebNode>>,
}

impl AncestorWeb {
    fn new(n: WebNode) -> Self {
        AncestorWeb {
            it: n.ancestor_iter(),
        }
    }
}

impl Iterator for AncestorWeb {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|w| SmiteOrWeb::Web(w))
    }
}

struct DescendSmite {
    it: Box<dyn Iterator<Item = SmiteNode>>,
}

impl DescendSmite {
    fn new(n: SmiteNode) -> Self {
        DescendSmite {
            it: n.descend_iter(),
        }
    }
}

impl Iterator for DescendSmite {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|n| SmiteOrWeb::Smite(n))
    }
}
struct DescendWeb {
    it: Box<dyn Iterator<Item = WebNode>>,
}

impl DescendWeb {
    fn new(n: WebNode) -> Self {
        DescendWeb {
            it: n.descend_iter(),
        }
    }
}

impl Iterator for DescendWeb {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|w| SmiteOrWeb::Web(w))
    }
}

struct NextSmite {
    it: Box<dyn Iterator<Item = SmiteNode>>,
}

impl NextSmite {
    fn new(n: SmiteNode) -> Self {
        NextSmite { it: n.next_iter() }
    }
}

impl Iterator for NextSmite {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|n| SmiteOrWeb::Smite(n))
    }
}
struct NextWeb {
    it: Box<dyn Iterator<Item = WebNode>>,
}

impl NextWeb {
    fn new(n: WebNode) -> Self {
        NextWeb { it: n.next_iter() }
    }
}

impl Iterator for NextWeb {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|w| SmiteOrWeb::Web(w))
    }
}

struct PrevSmite {
    it: Box<dyn Iterator<Item = SmiteNode>>,
}

impl PrevSmite {
    fn new(n: SmiteNode) -> Self {
        PrevSmite { it: n.prev_iter() }
    }
}

impl Iterator for PrevSmite {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|n| SmiteOrWeb::Smite(n))
    }
}
struct PrevWeb {
    it: Box<dyn Iterator<Item = WebNode>>,
}

impl PrevWeb {
    fn new(n: WebNode) -> Self {
        PrevWeb { it: n.prev_iter() }
    }
}

impl Iterator for PrevWeb {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|w| SmiteOrWeb::Web(w))
    }
}

struct AttributeSmite {
    it: Box<dyn Iterator<Item = SmiteNode>>,
}

impl AttributeSmite {
    fn new(n: SmiteNode) -> Self {
        AttributeSmite {
            it: n.attribute_iter(),
        }
    }
}

impl Iterator for AttributeSmite {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|n| SmiteOrWeb::Smite(n))
    }
}
struct AttributeWeb {
    it: Box<dyn Iterator<Item = WebNode>>,
}

impl AttributeWeb {
    fn new(n: WebNode) -> Self {
        AttributeWeb {
            it: n.attribute_iter(),
        }
    }
}

impl Iterator for AttributeWeb {
    type Item = SmiteOrWeb;
    fn next(&mut self) -> Option<SmiteOrWeb> {
        self.it.next().map(|w| SmiteOrWeb::Web(w))
    }
}
