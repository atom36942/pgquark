// An Excel workbook (.xlsx), written as it streams: a ZIP whose entries are stored, not compressed, each followed by its
// CRC and size (so nothing is held back), and one sheet of inline strings and numbers. Excel's own limit of 1,048,576 rows holds.

pub const ROWS_MAX: usize = 1_048_575; // under the header row

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
const ROOT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WORKBOOK: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Query result" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
const WORKBOOK_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;
const SHEET_START: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews>"#;
const SHEET_END: &str = "</sheetData></worksheet>";
const SHEET: &str = "xl/worksheets/sheet1.xml";

const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 { 0xEDB8_8320 ^ (value >> 1) } else { value >> 1 };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
};

fn crc_update(crc: u32, bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!crc, |crc, byte| CRC_TABLE[((crc ^ *byte as u32) & 0xFF) as usize] ^ (crc >> 8))
}

struct Entry {
    name: &'static str,
    crc: u32,
    size: u32,
    offset: u32,
}

// The workbook as bytes to send: `take` hands over what is ready.
pub struct Workbook {
    out: Vec<u8>,
    written: u64,
    entries: Vec<Entry>,
    open: Option<Entry>,
    rows: usize,
}

impl Workbook {
    pub fn new(columns: &[String]) -> Result<Workbook, String> {
        let mut book = Workbook { out: Vec::new(), written: 0, entries: Vec::new(), open: None, rows: 0 };
        for (name, text) in [("[Content_Types].xml", CONTENT_TYPES), ("_rels/.rels", ROOT_RELS), ("xl/workbook.xml", WORKBOOK), ("xl/_rels/workbook.xml.rels", WORKBOOK_RELS)] {
            book.begin(name)?;
            book.write(text.as_bytes())?;
            book.end();
        }
        book.begin(SHEET)?;
        book.write(SHEET_START.as_bytes())?;
        // widths before any row is known: room for the name, at least 12 characters, at most 40
        let mut widths = String::from("<cols>");
        for (index, name) in columns.iter().enumerate() {
            widths.push_str(&format!("<col min=\"{0}\" max=\"{0}\" width=\"{1}\" customWidth=\"1\"/>", index + 1, (name.chars().count() + 4).clamp(12, 40)));
        }
        widths.push_str("</cols><sheetData>");
        book.write(if columns.is_empty() { b"<sheetData>".as_slice() } else { widths.as_bytes() })?;
        let mut header = String::from("<row r=\"1\">");
        for name in columns {
            string_cell(&mut header, name);
        }
        header.push_str("</row>");
        book.write(header.as_bytes())?;
        Ok(book)
    }

    pub fn is_full(&self) -> bool {
        self.rows >= ROWS_MAX
    }

    // one row: a JSON object's values, in the query's column order
    pub fn row(&mut self, values: &[serde_json::Value]) -> Result<(), String> {
        self.rows += 1;
        let mut line = format!("<row r=\"{}\">", self.rows + 1);
        for value in values {
            match value {
                serde_json::Value::Null => line.push_str("<c/>"),
                serde_json::Value::Bool(flag) => line.push_str(&format!("<c t=\"b\"><v>{}</v></c>", u8::from(*flag))),
                // a number Excel would round (past 15 digits) stays text
                serde_json::Value::Number(number) if number.to_string().trim_start_matches('-').chars().filter(char::is_ascii_digit).count() <= 15 => line.push_str(&format!("<c><v>{number}</v></c>")),
                serde_json::Value::String(text) => string_cell(&mut line, text),
                other => string_cell(&mut line, &other.to_string()),
            }
        }
        line.push_str("</row>");
        self.write(line.as_bytes())
    }

    pub fn finish(&mut self) -> Result<(), String> {
        self.write(SHEET_END.as_bytes())?;
        self.end();
        let directory_at = self.offset()?;
        let mut directory = Vec::new();
        for entry in &self.entries {
            directory.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            directory.extend_from_slice(&[20, 0, 20, 0, 8, 0, 0, 0, 0, 0, 0x21, 0]); // made by, needed, flags (sizes after the data), stored, time, date (1980-01-01)
            directory.extend_from_slice(&entry.crc.to_le_bytes());
            directory.extend_from_slice(&entry.size.to_le_bytes());
            directory.extend_from_slice(&entry.size.to_le_bytes());
            directory.extend_from_slice(&(entry.name.len() as u16).to_le_bytes());
            directory.extend_from_slice(&[0; 12]); // extra, comment, disk, attributes
            directory.extend_from_slice(&entry.offset.to_le_bytes());
            directory.extend_from_slice(entry.name.as_bytes());
        }
        let count = (self.entries.len() as u16).to_le_bytes();
        let size = directory.len() as u32;
        directory.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        directory.extend_from_slice(&[0, 0, 0, 0]);
        directory.extend_from_slice(&count);
        directory.extend_from_slice(&count);
        directory.extend_from_slice(&size.to_le_bytes());
        directory.extend_from_slice(&directory_at.to_le_bytes());
        directory.extend_from_slice(&[0, 0]);
        self.put(&directory);
        Ok(())
    }

    pub fn ready(&self) -> usize {
        self.out.len()
    }

    pub fn take(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.out)
    }

    fn offset(&self) -> Result<u32, String> {
        u32::try_from(self.written).map_err(|_| "the workbook passed 4 GB, more than an .xlsx holds: download CSV instead".to_string())
    }

    fn put(&mut self, bytes: &[u8]) {
        self.out.extend_from_slice(bytes);
        self.written += bytes.len() as u64;
    }

    fn begin(&mut self, name: &'static str) -> Result<(), String> {
        let offset = self.offset()?;
        let mut header = Vec::new();
        header.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        header.extend_from_slice(&[20, 0, 8, 0, 0, 0, 0, 0, 0x21, 0]); // needed, flags, stored, time, date
        header.extend_from_slice(&[0; 12]); // crc and sizes: after the data
        header.extend_from_slice(&(name.len() as u16).to_le_bytes());
        header.extend_from_slice(&[0, 0]);
        header.extend_from_slice(name.as_bytes());
        self.put(&header);
        self.open = Some(Entry { name, crc: 0, size: 0, offset });
        Ok(())
    }

    fn write(&mut self, bytes: &[u8]) -> Result<(), String> {
        let entry = self.open.as_mut().expect("an entry is open");
        entry.crc = crc_update(entry.crc, bytes);
        entry.size = u32::try_from(entry.size as u64 + bytes.len() as u64).map_err(|_| "the sheet passed 4 GB, more than an .xlsx holds: download CSV instead".to_string())?;
        self.put(bytes);
        Ok(())
    }

    fn end(&mut self) {
        let entry = self.open.take().expect("an entry is open");
        let mut descriptor = Vec::new();
        descriptor.extend_from_slice(&0x0807_4b50u32.to_le_bytes());
        descriptor.extend_from_slice(&entry.crc.to_le_bytes());
        descriptor.extend_from_slice(&entry.size.to_le_bytes());
        descriptor.extend_from_slice(&entry.size.to_le_bytes());
        self.put(&descriptor);
        self.entries.push(entry);
    }
}

// text as an inline string; XML's five characters escaped, control characters XML cannot hold left out
fn string_cell(out: &mut String, text: &str) {
    out.push_str("<c t=\"inlineStr\"><is><t xml:space=\"preserve\">");
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => out.push(ch),
            ch if (ch as u32) < 0x20 => {}
            ch => out.push(ch),
        }
    }
    out.push_str("</t></is></c>");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_is_zip_s() {
        assert_eq!(crc_update(0, b"123456789"), 0xCBF4_3926);
        assert_eq!(crc_update(crc_update(0, b"12345"), b"6789"), 0xCBF4_3926);
    }

    #[test]
    fn writes_a_zip_with_every_part() {
        let mut book = Workbook::new(&["id".into(), "name".into()]).unwrap();
        book.row(&[serde_json::json!(1), serde_json::json!("a & <b>")]).unwrap();
        book.row(&[serde_json::json!(12345678901234567_i64), serde_json::Value::Null]).unwrap();
        book.finish().unwrap();
        let bytes = book.take();
        assert_eq!(&bytes[..4], b"PK\x03\x04");
        assert_eq!(&bytes[bytes.len() - 22..bytes.len() - 18], b"PK\x05\x06");
        assert_eq!(u16::from_le_bytes([bytes[bytes.len() - 12], bytes[bytes.len() - 11]]), 5);
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("a &amp; &lt;b&gt;"));
        assert!(text.contains("<t xml:space=\"preserve\">12345678901234567</t>"), "past 15 digits: text");
        assert!(text.contains("<c><v>1</v></c>"));
    }
}
