import importlib.util
import py_compile
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MD2DOCX_PY = ROOT / "md2docx.py"
SAMPLE_MD = ROOT / "examples" / "sample.md"
DATA_YAML = ROOT / "examples" / "data.yaml"


def _has_python_deps() -> bool:
    try:
        import docx  # noqa: F401
        import jinja2  # noqa: F401
        import markdown_it  # noqa: F401
        import yaml  # noqa: F401
        return hasattr(docx, "Document")
    except Exception:
        return False


HAS_DEPS = _has_python_deps()


def _load_md2docx():
    spec = importlib.util.spec_from_file_location("md2docx", MD2DOCX_PY)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class TestMd2DocxPython(unittest.TestCase):
    def test_syntax_compiles(self):
        py_compile.compile(str(MD2DOCX_PY), doraise=True)

    @unittest.skipUnless(HAS_DEPS, "Потрібні залежності з requirements.txt (python-docx, pyyaml, jinja2, markdown-it-py)")
    def test_check_and_convert_with_reference_doc(self):
        import docx

        mod = _load_md2docx()
        report = mod.check_document(SAMPLE_MD, [DATA_YAML], {})
        self.assertIn("Перевірка документа", report)

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            ref_path = tmp_path / "ref.docx"
            out_path = tmp_path / "out.docx"

            ref_doc = docx.Document()
            ref_doc.save(str(ref_path))

            mod.convert(
                SAMPLE_MD,
                [DATA_YAML],
                {},
                out_path,
                reference_docx=ref_path,
            )
            self.assertTrue(out_path.exists())
            self.assertGreater(out_path.stat().st_size, 0)

            with self.assertRaises(FileNotFoundError):
                mod.convert(
                    SAMPLE_MD,
                    [DATA_YAML],
                    {},
                    out_path,
                    reference_docx=tmp_path / "missing.docx",
                )


if __name__ == "__main__":
    unittest.main()
