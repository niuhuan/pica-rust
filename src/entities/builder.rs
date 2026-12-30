use crate::entities::{ComicSimple, PageData, Sort};
use crate::errors::Result;
use crate::pica_client::Client;
use std::future::IntoFuture;
use std::pin::Pin;

/// 漫画查询的链式写法，可以直接 `.await`。
pub struct ComicsBuilder<'a> {
    client: &'a Client,
    category: Option<String>,
    tag: Option<String>,
    author: Option<String>,
    creator_id: Option<String>,
    chinese_team: Option<String>,
    sort: Sort,
    page: i32,
}

impl<'a> ComicsBuilder<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self {
            client,
            category: None,
            tag: None,
            author: None,
            creator_id: None,
            chinese_team: None,
            sort: Sort::SORT_DEFAULT,
            page: 1,
        }
    }

    /// 按分类筛选。
    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }
    /// 按标签筛选。
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }
    /// 按作者筛选。
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.author = Some(author.into());
        self
    }
    /// 按上传者筛选。
    pub fn creator_id(mut self, creator_id: impl Into<String>) -> Self {
        self.creator_id = Some(creator_id.into());
        self
    }
    /// 按汉化组筛选。
    pub fn chinese_team(mut self, ct: impl Into<String>) -> Self {
        self.chinese_team = Some(ct.into());
        self
    }
    /// 排序方式。
    pub fn sort(mut self, sort: Sort) -> Self {
        self.sort = sort;
        self
    }
    /// 页码，从 1 开始。
    pub fn page(mut self, page: i32) -> Self {
        self.page = page;
        self
    }
}

impl<'a> IntoFuture for ComicsBuilder<'a> {
    type Output = Result<PageData<ComicSimple>>;
    type IntoFuture = Pin<Box<dyn std::future::Future<Output = Self::Output> + Send + 'a>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.client
                .comics(
                    self.category,
                    self.tag,
                    self.author,
                    self.creator_id,
                    self.chinese_team,
                    self.sort,
                    self.page,
                )
                .await
        })
    }
}
