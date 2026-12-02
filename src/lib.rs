use std::collections::BTreeMap;
use std::io;

use io::BufWriter;
use io::Write;

use io::BufRead;
use io::Read;

use zrip::FrameEncoder;

#[derive(Debug, PartialEq, Eq, Clone, Default)]
pub struct TinyLUT {
    str2ix: BTreeMap<String, u8>,
    ix2str: BTreeMap<u8, String>,
}

impl TinyLUT {
    pub fn clear(&mut self) {
        self.str2ix.clear();
        self.ix2str.clear();
    }
}

impl TinyLUT {
    pub fn len(&self) -> usize {
        self.str2ix.len()
    }

    pub fn is_empty(&self) -> bool {
        self.str2ix.is_empty()
    }
}

impl TinyLUT {
    pub fn get_ix(&self, s: &str) -> Option<u8> {
        self.str2ix.get(s).copied()
    }
}

impl TinyLUT {
    pub fn get_last_ix(&self) -> Option<u8> {
        self.ix2str.last_key_value().map(|pair| pair.0).copied()
    }

    pub fn next_ix(&self) -> Result<u8, io::Error> {
        let olast: Option<u8> = self.get_last_ix();
        let Some(last) = olast else {
            // the dict is empty now
            return Ok(0);
        };

        let onext: Option<u8> = last.checked_add(1);
        onext.ok_or_else(|| io::Error::new(io::ErrorKind::StorageFull, "too many entries already"))
    }
}

impl TinyLUT {
    pub fn insert(&mut self, s: &str, ix: u8) {
        self.str2ix.insert(s.into(), ix);
        self.ix2str.insert(ix, s.into());
    }

    pub fn try_get_or_insert(&mut self, neo: &str) -> Result<u8, io::Error> {
        let oix: Option<u8> = self.get_ix(neo);
        if let Some(ix) = oix {
            return Ok(ix);
        }

        let next: u8 = self.next_ix()?;
        self.insert(neo, next);
        Ok(next)
    }
}

impl TinyLUT {
    pub fn index2str(&self) -> &BTreeMap<u8, String> {
        &self.ix2str
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Skippable(u32);

impl Skippable {
    pub const SKIP0: Self = Self(0x184d_2a50);
    pub const SKIP1: Self = Self(0x184d_2a51);
    pub const SKIP2: Self = Self(0x184d_2a52);
    pub const SKIP3: Self = Self(0x184d_2a53);
    pub const SKIP4: Self = Self(0x184d_2a54);
    pub const SKIP5: Self = Self(0x184d_2a55);
    pub const SKIP6: Self = Self(0x184d_2a56);
    pub const SKIP7: Self = Self(0x184d_2a57);
    pub const SKIP8: Self = Self(0x184d_2a58);
    pub const SKIP9: Self = Self(0x184d_2a59);
    pub const SKIPA: Self = Self(0x184d_2a5a);
    pub const SKIPB: Self = Self(0x184d_2a5b);
    pub const SKIPC: Self = Self(0x184d_2a5c);
    pub const SKIPD: Self = Self(0x184d_2a5d);
    pub const SKIPF: Self = Self(0x184d_2a5f);
}

impl Default for Skippable {
    fn default() -> Self {
        Self::SKIPC
    }
}

pub fn strings2lines<W>(lut: &BTreeMap<u8, String>, wtr: &mut W, sep: u8) -> Result<(), io::Error>
where
    W: Write,
{
    for val in lut.values() {
        let s: &[u8] = val.as_bytes();
        wtr.write_all(s)?;
        wtr.write_all(&[sep])?;
    }
    Ok(())
}

pub fn separator2strs2lines<W>(
    sep: u8,
) -> impl Fn(&BTreeMap<u8, String>, &mut W) -> Result<(), io::Error>
where
    W: Write,
{
    move |lut: &BTreeMap<_, _>, wtr: &mut W| strings2lines(lut, wtr, sep)
}

pub fn strings2elen(lut: &BTreeMap<u8, String>) -> Result<u32, io::Error> {
    let otot: Option<usize> = lut
        .values()
        .try_fold(0usize, |state, next| state.checked_add(next.len()));
    let ototlines: Option<usize> = otot.and_then(|t| t.checked_add(lut.len()));
    let ou: Option<u32> = ototlines.and_then(|u| u.try_into().ok());
    ou.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "too many string bytes"))
}

impl Skippable {
    pub fn map2to_skippable_frame<W, L, E>(
        &self,
        lut: &BTreeMap<u8, String>,
        wtr: &mut W,
        encoded_len: L,
        encoder: E,
    ) -> Result<(), io::Error>
    where
        W: Write,
        L: Fn(&BTreeMap<u8, String>) -> Result<u32, io::Error>,
        E: Fn(&BTreeMap<u8, String>, &mut W) -> Result<(), io::Error>,
    {
        let mnole: [u8; 4] = self.0.to_le_bytes();
        wtr.write_all(&mnole)?;

        let elen: u32 = encoded_len(lut)?;
        let ele: [u8; 4] = elen.to_le_bytes();
        wtr.write_all(&ele)?;

        encoder(lut, wtr)?;
        Ok(())
    }
}

impl Skippable {
    pub fn map2to_skippable_frame_default<W>(
        &self,
        lut: &BTreeMap<u8, String>,
        wtr: &mut W,
        sep: u8,
    ) -> Result<(), io::Error>
    where
        W: Write,
    {
        self.map2to_skippable_frame(lut, wtr, strings2elen, separator2strs2lines(sep))
    }
}

pub const ZSTD_SKIPPABLE_HEADER_MAGIC_NO: u32 = 0x184d_2a5e;
pub const ZSTD_SKIPPABLE_FOOTER_MAGIC_NO: u32 = 0x8f92_eab1;

pub struct SeekTable {
    pub compressed_size: u32,
    pub original_size: u32,
}

impl SeekTable {
    pub fn write_header<W>(frame_size: u32, wtr: &mut W) -> Result<(), io::Error>
    where
        W: Write,
    {
        wtr.write_all(&ZSTD_SKIPPABLE_HEADER_MAGIC_NO.to_le_bytes())?;
        let le: [u8; 4] = frame_size.to_le_bytes();
        wtr.write_all(&le)
    }
}

impl SeekTable {
    pub fn write_footer<W>(frame_count: u32, wtr: &mut W) -> Result<(), io::Error>
    where
        W: Write,
    {
        let le: [u8; 4] = frame_count.to_le_bytes();
        wtr.write_all(&le)?;
        wtr.write_all(&[0])?; // no checksum
        wtr.write_all(&ZSTD_SKIPPABLE_FOOTER_MAGIC_NO.to_le_bytes())
    }
}

impl SeekTable {
    pub fn into_writer<W>(self, wtr: &mut W) -> Result<(), io::Error>
    where
        W: Write,
    {
        let framecnt: u32 = 1; // always single frame
        let framesiz: u32 = 9 + 8; // 9 for footer, 4+4 for the table
        Self::write_header(framesiz, wtr)?;
        wtr.write_all(&self.compressed_size.to_le_bytes())?;
        wtr.write_all(&self.original_size.to_le_bytes())?;
        Self::write_footer(framecnt, wtr)
    }
}

pub fn brdr2lut2indices<R>(
    mut lines: R,
    buf4line: &mut String,
    lut: &mut TinyLUT,
    maxline: u64,
    maxix: u32,
    buf4ix: &mut Vec<u8>,
) -> Result<(), io::Error>
where
    R: BufRead,
{
    buf4ix.clear();
    lut.clear();

    let maxsz: usize = maxix.try_into().map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid max index count {maxix}: {e}"),
        )
    })?;

    let rdr: &mut R = &mut lines;

    loop {
        buf4line.clear();
        let mut taken = rdr.take(maxline);
        let sz: usize = taken.read_line(buf4line)?;
        if 0 == sz {
            return Ok(());
        }
        let line: &str = buf4line;
        let nolf: &str = line.trim_end();
        let ix: u8 = lut.try_get_or_insert(nolf)?;

        let icnt: usize = buf4ix.len();
        if maxsz <= icnt {
            return Err(io::Error::new(
                io::ErrorKind::StorageFull,
                format!("too many indices already: {icnt}"),
            ));
        }
        buf4ix.push(ix);
    }
}

pub const MAX_LINE_LEN_DEFAULT: u64 = 65535;
pub const MAX_INDICES_DEFAULT: u32 = 65535;
pub const LUT_SEP_DEFAULT: u8 = 0x0a;

pub const BUFCAP4LINE_DEFAULT: usize = 1024;
pub const BUFCAP4INDEX_DEFAULT: usize = 1024;
pub const BUFCAP4ZSTD_DEFAULT: usize = 1024;

pub struct SimpleConfig {
    pub max_line_len: u64,
    pub max_indices: u32,
    pub lut_sep: u8,
    pub skip: Skippable,
    pub level: i32,

    pub bufcap4line: usize,
    pub bufcap4index: usize,
    pub bufcap4zstd: usize,
}

impl Default for SimpleConfig {
    fn default() -> Self {
        Self {
            max_line_len: MAX_LINE_LEN_DEFAULT,
            max_indices: MAX_INDICES_DEFAULT,
            lut_sep: LUT_SEP_DEFAULT,
            skip: Skippable::default(),
            level: zrip::DEFAULT_LEVEL,
            bufcap4line: BUFCAP4LINE_DEFAULT,
            bufcap4index: BUFCAP4INDEX_DEFAULT,
            bufcap4zstd: BUFCAP4ZSTD_DEFAULT,
        }
    }
}

impl SimpleConfig {
    pub fn brdr2lut2zeek_default<R, W>(&self, lines: R, mut wtr: W) -> Result<(), io::Error>
    where
        R: BufRead,
        W: Write,
    {
        let mut buf4line: String = String::with_capacity(self.bufcap4line);
        let mut buf4ix: Vec<u8> = Vec::with_capacity(self.bufcap4index);
        let mut lut: TinyLUT = TinyLUT::default();

        brdr2lut2indices(
            lines,
            &mut buf4line,
            &mut lut,
            self.max_line_len,
            self.max_indices,
            &mut buf4ix,
        )?;
        let lut_raw: &BTreeMap<u8, String> = lut.index2str();
        self.skip
            .map2to_skippable_frame_default(lut_raw, &mut wtr, self.lut_sep)?;

        let buf4zstd: Vec<u8> = Vec::with_capacity(self.bufcap4zstd);

        let mut enc = FrameEncoder::new(buf4zstd, self.level).map_err(io::Error::other)?;
        enc.write_all(&buf4ix)?;
        enc.flush()?;
        let encoded: Vec<u8> = enc.finish()?;
        let csz: usize = encoded.len();
        let osz: usize = buf4ix.len();
        let compressed_size: u32 = csz.try_into().map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("too many compressed bytes {csz}: {e}"),
            )
        })?;
        let original_size: u32 = osz.try_into().map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("too many original bytes {osz}: {e}"),
            )
        })?;
        let stab = SeekTable {
            compressed_size,
            original_size,
        };
        wtr.write_all(&encoded)?;
        stab.into_writer(&mut wtr)?;
        wtr.flush()
    }
}

impl SimpleConfig {
    pub fn stdin2lut2zeek2stdout_default(&self) -> Result<(), io::Error> {
        let o = io::stdout();
        let mut ol = o.lock();
        self.brdr2lut2zeek_default(io::stdin().lock(), BufWriter::new(&mut ol))?;
        ol.flush()
    }
}
