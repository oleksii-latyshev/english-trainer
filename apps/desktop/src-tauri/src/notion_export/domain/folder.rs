use super::schema::Table;
use crate::notion_export::error::NotionError;

const PREFERRED_FOLDER_TITLE: &str = "English";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedPage {
    pub id: String,
    pub title: String,
    pub parent_page_id: Option<String>,
    pub is_inside_database: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedDataSource {
    pub id: String,
    pub title: String,
    pub database_id: Option<String>,
    pub parent_page_id: Option<String>,
}

pub fn choose_folder(pages: &[SharedPage]) -> Result<&SharedPage, NotionError> {
    let candidates: Vec<&SharedPage> = pages
        .iter()
        .filter(|page| !page.is_inside_database)
        .filter(|page| {
            !page
                .parent_page_id
                .as_ref()
                .is_some_and(|parent| pages.iter().any(|other| &other.id == parent))
        })
        .collect();
    match candidates.as_slice() {
        [] => Err(NotionError::NoSharedPage),
        [only] => Ok(only),
        several => {
            let mut preferred = several.iter().filter(|page| {
                page.title
                    .trim()
                    .eq_ignore_ascii_case(PREFERRED_FOLDER_TITLE)
            });
            match (preferred.next(), preferred.next()) {
                (Some(page), None) => Ok(page),
                _ => Err(NotionError::SeveralSharedPages),
            }
        }
    }
}

pub fn find_child_page<'a>(
    pages: &'a [SharedPage],
    folder_id: &str,
    title: &str,
) -> Option<&'a SharedPage> {
    pages
        .iter()
        .find(|page| page.title == title && page.parent_page_id.as_deref() == Some(folder_id))
}

pub fn find_table(
    sources: &[SharedDataSource],
    table: Table,
) -> impl Iterator<Item = &SharedDataSource> {
    sources
        .iter()
        .filter(move |source| source.title == table.title())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(id: &str, title: &str, parent: Option<&str>) -> SharedPage {
        SharedPage {
            id: id.into(),
            title: title.into(),
            parent_page_id: parent.map(str::to_owned),
            is_inside_database: false,
        }
    }

    #[test]
    fn the_only_page_is_the_folder_and_its_children_do_not_count() {
        let pages = [page("a", "Home", None), page("b", "My English", Some("a"))];
        assert_eq!(choose_folder(&pages).unwrap().id, "a");
    }

    #[test]
    fn a_page_inside_a_database_is_never_the_folder() {
        let mut row = page("row", "English", None);
        row.is_inside_database = true;
        assert!(matches!(
            choose_folder(&[row]),
            Err(NotionError::NoSharedPage)
        ));
    }

    #[test]
    fn among_several_pages_only_a_single_english_one_is_chosen() {
        let pages = [page("a", "Home", None), page("b", "english", None)];
        assert_eq!(choose_folder(&pages).unwrap().id, "b");
        let twins = [page("a", "English", None), page("b", "English", None)];
        assert!(matches!(
            choose_folder(&twins),
            Err(NotionError::SeveralSharedPages)
        ));
        let neither = [page("a", "Home", None), page("b", "Work", None)];
        assert!(matches!(
            choose_folder(&neither),
            Err(NotionError::SeveralSharedPages)
        ));
    }
}
