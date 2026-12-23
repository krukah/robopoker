//! Bulk data upload via PostgreSQL's binary COPY protocol.
use crate::Ensure;
use crate::Measure;
use crate::Row;
use crate::Schema;
use tokio_postgres::Client;
use tokio_postgres::binary_copy::BinaryCopyInWriter;

/// Bulk data upload via PostgreSQL's binary COPY protocol.
///
/// The binary format skips text parsing and maps onto Rust's native types, so a
/// clustering run uploads millions of rows in seconds rather than hours.
#[async_trait::async_trait]
pub trait Streamable: Schema + Sized + Send {
    /// The row type for binary serialization.
    type Row: Row;

    /// Converts this collection into an iterator of rows for streaming.
    fn rows(self) -> impl Iterator<Item = Self::Row> + Send;
    /// Streams all rows to PostgreSQL via binary COPY.
    async fn stream(self, client: &Client) {
        client.ensure::<Self>().await;
        Measure::measure("stream", async {
            let sink = client.copy_in(Self::copy()).await.expect("copy_in");
            let writer = BinaryCopyInWriter::new(sink, Self::columns());
            futures::pin_mut!(writer);
            for row in self.rows() {
                row.write(writer.as_mut()).await;
            }
            writer.finish().await.expect("finish");
        })
        .await;
    }

    /// Creates indices (including any derived-column population SQL the
    /// implementation folds in) and optimizes the table for read-heavy
    /// access. Call once after all data has been uploaded.
    async fn finalize(client: &Client) {
        tracing::debug!(table = Self::name(), "indexing table");
        Measure::measure("index", client.batch_execute(Self::indices()))
            .await
            .expect("indices");
        tracing::debug!(table = Self::name(), "freezing table");
        Measure::measure("freeze", client.batch_execute(Self::freeze()))
            .await
            .expect("freeze");
    }
}
