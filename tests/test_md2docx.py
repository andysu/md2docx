import importlib.util
import py_compile
import sys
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
    if "md2docx" in sys.modules:
        return sys.modules["md2docx"]
    spec = importlib.util.spec_from_file_location("md2docx", MD2DOCX_PY)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = mod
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

    @unittest.skipUnless(HAS_DEPS, "Потрібні залежності з requirements.txt (python-docx, pyyaml, jinja2, markdown-it-py)")
    def test_multipage_table_xml_properties(self):
        import xml.etree.ElementTree as ET
        import zipfile

        mod = _load_md2docx()
        lines = ["| Колонка A | Колонка B |", "|---|---|"]
        for i in range(1, 31):
            lines.append(f"| Рядок {i} | Значення {i} |")
        md_text = "\n".join(lines) + "\n"

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            md_path = tmp_path / "table.md"
            out_path = tmp_path / "table.docx"
            md_path.write_text(md_text, encoding="utf-8")

            mod.convert(md_path, [], {}, out_path)
            with zipfile.ZipFile(out_path) as zf:
                xml_bytes = zf.read("word/document.xml")

            ns = {"w": "http://schemas.openxmlformats.org/wordprocessingml/2006/main"}
            root = ET.fromstring(xml_bytes)
            rows = root.findall(".//w:tbl/w:tr", ns)
            self.assertEqual(len(rows), 31)
            for idx, tr in enumerate(rows):
                tr_pr = tr.find("w:trPr", ns)
                self.assertIsNotNone(tr_pr)
                self.assertIsNotNone(tr_pr.find("w:cantSplit", ns))
                if idx == 0:
                    self.assertIsNotNone(tr_pr.find("w:tblHeader", ns))
                else:
                    self.assertIsNone(tr_pr.find("w:tblHeader", ns))

    @unittest.skipUnless(HAS_DEPS, "Потрібні залежності з requirements.txt")
    def test_autonomous_pdf_and_pin_encryption(self):
        mod = _load_md2docx()
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            pdf_out = tmp_path / "sample.pdf"
            enc_pdf_out = tmp_path / "sample_pin.pdf"

            mod.convert(SAMPLE_MD, [DATA_YAML], {}, pdf_out)
            self.assertTrue(pdf_out.exists())
            raw = pdf_out.read_bytes()
            self.assertTrue(raw.startswith(b"%PDF-"))

            mod.convert(SAMPLE_MD, [DATA_YAML], {}, enc_pdf_out, pdf_pin="1234")
            self.assertTrue(enc_pdf_out.exists())
            enc_raw = enc_pdf_out.read_bytes()
            self.assertTrue(enc_raw.startswith(b"%PDF-"))
            self.assertIn(b"/Encrypt", enc_raw)


if __name__ == "__main__":
    unittest.main()
