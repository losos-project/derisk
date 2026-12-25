//! What a document in the index holds.

use tantivy::schema::{
    Field, INDEXED, IndexRecordOption, STORED, STRING, Schema, TextFieldIndexing, TextOptions,
};

use super::words::WORDS;

/// The schema's fields.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fields {
    /// The absolute path, whole: what a document is replaced and deleted by.
    pub(super) path: Field,
    /// The folder it is in, whole: what a folder's direct entries are
    /// found by.
    pub(super) dir: Field,
    /// Every folder it is in, from home down, whole: what a folder's whole
    /// tree is found and deleted by.
    pub(super) ancestors: Field,
    /// Its name, in words.
    pub(super) name: Field,
    /// The folders it is in under home, in words.
    pub(super) folders: Field,
    /// A text file's words; not stored, since a snippet is read from the
    /// file as it is when it is searched.
    pub(super) content: Field,
    pub(super) modified: Field,
    pub(super) size: Field,
    pub(super) folder: Field,
}

pub(super) fn schema() -> (Schema, Fields) {
    let mut builder = Schema::builder();
    let words = TextOptions::default().set_indexing_options(
        TextFieldIndexing::default()
            .set_tokenizer(WORDS)
            .set_index_option(IndexRecordOption::WithFreqs),
    );
    let fields = Fields {
        path: builder.add_text_field("path", STRING | STORED),
        dir: builder.add_text_field("dir", STRING),
        ancestors: builder.add_text_field("ancestors", STRING),
        name: builder.add_text_field("name", words.clone()),
        folders: builder.add_text_field("folders", words.clone()),
        content: builder.add_text_field("content", words),
        modified: builder.add_u64_field("modified", STORED),
        size: builder.add_u64_field("size", STORED),
        folder: builder.add_bool_field("folder", STORED | INDEXED),
    };
    (builder.build(), fields)
}
