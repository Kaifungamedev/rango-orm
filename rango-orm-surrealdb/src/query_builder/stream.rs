use super::*;
use crate::row::decode;
use futures_core::Stream;
use futures_core::future::BoxFuture;
use rango_orm_core::{Error, Result};
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};
use surrealdb::types::Value;

/// Rows of a query decoded one at a time, from [`QueryBuilder::stream`]. Implements
/// `futures_core::Stream`; the inherent [`next`](Self::next) needs no combinator crate.
///
/// The SurrealDB SDK has no cursor over a `SELECT`: the records arrive in one response and
/// are decoded into `M` one by one as the stream is polled, so peak memory holds the raw
/// records but never a second `Vec<M>`.
pub struct RowStream<'a, M> {
    state: State<'a>,
    span: tracing::Span,
    seen: usize,
    pk: &'static str,
    _m: PhantomData<fn() -> M>,
}

enum State<'a> {
    Fetching(BoxFuture<'a, Result<Vec<Value>>>),
    Rows(std::vec::IntoIter<Value>),
    Done,
}

impl<M: FromRow> RowStream<'_, M> {
    /// The next row, `None` after the last one.
    pub async fn next(&mut self) -> Option<Result<M>> {
        std::future::poll_fn(|cx| Pin::new(&mut *self).poll_next(cx)).await
    }
}

impl<M: FromRow> Stream for RowStream<'_, M> {
    type Item = Result<M>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        let _entered = this.span.enter();
        loop {
            match &mut this.state {
                State::Fetching(fut) => match std::task::ready!(fut.as_mut().poll(cx)) {
                    Ok(rows) => this.state = State::Rows(rows.into_iter()),
                    Err(e) => {
                        this.state = State::Done;
                        return Poll::Ready(Some(Err(e)));
                    }
                },
                State::Rows(rows) => {
                    return Poll::Ready(match rows.next() {
                        Some(row) => {
                            this.seen += 1;
                            Some(decode::<M>(&row, Some(this.pk)))
                        }
                        None => {
                            this.span.record("db.rows", this.seen);
                            this.state = State::Done;
                            None
                        }
                    });
                }
                State::Done => return Poll::Ready(None),
            }
        }
    }
}

impl<'a, M> QueryBuilder<'a, M>
where
    M: Model + ModelValues + FromRow,
{
    /// Run the query and decode the records one at a time as the stream is polled. No
    /// default row cap: `.limit()` is honoured, nothing else bounds the count. Relations
    /// are not loaded: `select_related` / `prefetch_related` are `Error::Invalid` here;
    /// use `.all()` for those. See [`RowStream`] for memory use on SurrealDB.
    ///
    /// The stream borrows the pool or transaction the builder was made with.
    pub fn stream(mut self) -> Result<RowStream<'a, M>> {
        self.f.ensure_valid()?;
        if !self.f.select_related_specs().is_empty() || !self.f.prefetch_specs().is_empty() {
            return Err(Error::Invalid(
                "stream() does not load relations; use all() with select_related / prefetch_related"
                    .into(),
            ));
        }
        if matches!(self.conn, Conn::Detached) {
            return Err(Error::Invalid(
                "a sub-query builder has no connection and cannot be executed".into(),
            ));
        }
        self.f = self.f.unlimited();
        let (sql, binds) = self.f.select_sql();
        let conn = self.conn;
        let fut: BoxFuture<'a, Result<Vec<Value>>> =
            Box::pin(async move { conn.rows(&sql, vars(binds)).await });
        let span = tracing::info_span!(
            "db.query",
            db.system = "surrealdb",
            db.operation = "SELECT",
            db.sql.table = M::table_name(),
            db.rows = tracing::field::Empty,
            otel.kind = "client"
        );
        Ok(RowStream {
            state: State::Fetching(fut),
            span,
            seen: 0,
            pk: M::pk_column(),
            _m: PhantomData,
        })
    }
}
