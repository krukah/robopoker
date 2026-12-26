//! Every blueprint row at each save, as Parquet on local disk.
use nlhe::Wire;
use parquet::data_type::*;
use parquet::file::writer::SerializedFileWriter;
use parquet::file::writer::SerializedRowGroupWriter;
use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

/// One `<epoch>.parquet` per save under `TRAJECTORY_DIR`: the profile's raw values, keyed like
/// the blueprint table. Diff any two saves by joining on `(past, present, choices, context, edge)`.
pub struct Trajectory {
    dir: PathBuf,
}

impl From<PathBuf> for Trajectory {
    fn from(dir: PathBuf) -> Self {
        Self { dir }
    }
}

impl Trajectory {
    const GROUP: usize = 1 << 20;
    const SCHEMA: &str = "message trajectory {
        REQUIRED INT64      epoch;
        REQUIRED BYTE_ARRAY past;
        REQUIRED INT32      present (INTEGER(16, true));
        REQUIRED INT64      choices;
        REQUIRED INT32      context;
        REQUIRED INT64      edge;
        REQUIRED DOUBLE     weight;
        REQUIRED DOUBLE     regret;
        REQUIRED FLOAT      payoff;
        REQUIRED INT64      visits (INTEGER(64, false));
    }";

    /// Recording is on only when `TRAJECTORY_DIR` is set.
    pub fn env() -> Option<Self> {
        std::env::var_os("TRAJECTORY_DIR").map(PathBuf::from).map(Self::from)
    }

    fn dir(&self) -> &std::path::Path {
        &self.dir
    }

    /// Written to a `.part` file and renamed, so a reader never sees half a save.
    pub fn record<I>(&self, epoch: usize, rows: I)
    where
        I: Iterator<Item = Wire>,
    {
        let start = Instant::now();
        let path = self.dir().join(format!("{epoch:012}.parquet"));
        let part = path.with_extension("part");
        std::fs::create_dir_all(self.dir()).expect("create trajectory dir");
        let mut file = SerializedFileWriter::new(
            File::create(&part).expect("create trajectory file"),
            Self::schema(),
            Self::properties(),
        )
        .expect("open parquet writer");
        let mut rows = rows.peekable();
        while rows.peek().is_some() {
            Self::group(&mut file, epoch, &rows.by_ref().take(Self::GROUP).collect::<Vec<_>>());
        }
        file.close().expect("close trajectory file");
        std::fs::rename(&part, &path).expect("publish trajectory file");
        tracing::debug!(
            epoch,
            mb = std::fs::metadata(&path).expect("stat trajectory file").len() >> 20,
            ms = start.elapsed().as_millis(),
            "trajectory saved"
        );
    }

    fn group(file: &mut SerializedFileWriter<File>, epoch: usize, rows: &[Wire]) {
        let mut group = file.next_row_group().expect("open row group");
        Self::column::<Int64Type>(&mut group, &vec![epoch as i64; rows.len()]);
        Self::column::<ByteArrayType>(
            &mut group,
            &rows
                .iter()
                .map(|w| ByteArray::from(w.past().bytes()))
                .collect::<Vec<_>>(),
        );
        Self::column::<Int32Type>(
            &mut group,
            &rows
                .iter()
                .map(|w| i32::from(i16::from(w.present())))
                .collect::<Vec<_>>(),
        );
        Self::column::<Int64Type>(&mut group, &rows.iter().map(|w| i64::from(w.choices())).collect::<Vec<_>>());
        Self::column::<Int32Type>(&mut group, &rows.iter().map(|w| i32::from(w.context())).collect::<Vec<_>>());
        Self::column::<Int64Type>(
            &mut group,
            &rows
                .iter()
                .map(|w| u64::from(w.edge()).cast_signed())
                .collect::<Vec<_>>(),
        );
        Self::column::<DoubleType>(&mut group, &rows.iter().map(Wire::weight).collect::<Vec<_>>());
        Self::column::<DoubleType>(&mut group, &rows.iter().map(Wire::regret).collect::<Vec<_>>());
        Self::column::<FloatType>(&mut group, &rows.iter().map(Wire::payoff).collect::<Vec<_>>());
        Self::column::<Int64Type>(&mut group, &rows.iter().map(|w| w.visits().cast_signed()).collect::<Vec<_>>());
        group.close().expect("close row group");
    }

    fn column<T>(group: &mut SerializedRowGroupWriter<'_, File>, values: &[T::T])
    where
        T: DataType,
    {
        let mut column = group.next_column().expect("open column").expect("column in schema");
        column
            .typed::<T>()
            .write_batch(values, None, None)
            .expect("write column");
        column.close().expect("close column");
    }

    fn schema() -> Arc<parquet::schema::types::Type> {
        Arc::new(parquet::schema::parser::parse_message_type(Self::SCHEMA).expect("trajectory schema"))
    }

    /// Byte-stream split lays a float column out exponent bytes first, which zstd compresses well.
    fn properties() -> Arc<parquet::file::properties::WriterProperties> {
        ["weight", "regret", "payoff"]
            .into_iter()
            .map(parquet::schema::types::ColumnPath::from)
            .fold(
                parquet::file::properties::WriterProperties::builder().set_compression(
                    parquet::basic::Compression::ZSTD(parquet::basic::ZstdLevel::try_new(3).expect("zstd level")),
                ),
                |props, path| {
                    props
                        .set_column_dictionary_enabled(path.clone(), false)
                        .set_column_encoding(path, parquet::basic::Encoding::BYTE_STREAM_SPLIT)
                },
            )
            .build()
            .into()
    }
}
