use pyo3::prelude::*;

#[pyclass(module = "astroid._accel")]
pub struct NodesOfClass {
    items: Vec<Py<PyAny>>,
    position: usize,
}

#[pymethods]
impl NodesOfClass {
    fn __iter__(iterator: PyRef<'_, Self>) -> PyRef<'_, Self> {
        iterator
    }

    fn __next__(&mut self, py: Python<'_>) -> Option<Py<PyAny>> {
        let item = self.items.get(self.position)?.clone_ref(py);
        self.position += 1;
        Some(item)
    }

    fn __length_hint__(&self) -> usize {
        self.items.len() - self.position
    }
}

/// Backs `NodeNG.nodes_of_class`.
#[pyfunction]
#[pyo3(signature = (node, klass, skip_klass=None))]
pub fn nodes_of_class<'py>(
    py: Python<'py>,
    node: &Bound<'py, PyAny>,
    klass: &Bound<'py, PyAny>,
    skip_klass: Option<&Bound<'py, PyAny>>,
) -> PyResult<NodesOfClass> {
    let mut items = Vec::new();

    if node.is_instance(klass)? {
        items.push(node.clone().unbind());
    }

    let Some(skip_klass) = skip_klass else {
        for child_node in node.call_method0("get_children")?.try_iter()? {
            items.extend(nodes_of_class(py, &child_node?, klass, skip_klass)?.items);
        }
        return Ok(NodesOfClass { items, position: 0 });
    };

    for child_node in node.call_method0("get_children")?.try_iter()? {
        let child_node = child_node?;
        if child_node.is_instance(skip_klass)? {
            continue;
        }
        items.extend(nodes_of_class(py, &child_node, klass, Some(skip_klass))?.items);
    }
    Ok(NodesOfClass { items, position: 0 })
}
