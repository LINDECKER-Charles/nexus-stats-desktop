//! An older version was started again after the adoption, and left a database of its own.

use super::adopting::{FORMER, installed, journaled};
use super::profile_support::{Installation, NOW};
use super::support::{AUTHOR, OTHER_AUTHOR};
use crate::error::CoreError;

#[tokio::test]
async fn a_former_database_never_replaces_a_profile() {
    for followed in [AUTHOR, OTHER_AUTHOR] {
        let installation = Installation::new(NOW);
        let profiles = installation.open();
        profiles.add(followed).await.unwrap();
        drop(profiles);
        std::fs::write(installation.files().former(), FORMER).unwrap();

        let profiles = installation.open();
        assert_eq!(profiles.members(), [followed]);
        let mods = profiles
            .service(followed)
            .await
            .unwrap()
            .mods()
            .await
            .unwrap();
        assert!(mods.is_empty());
        assert_eq!(
            std::fs::read(installation.files().former()).unwrap(),
            FORMER
        );
    }
}

/// Otherwise the next start would take it for the database of an account to follow.
#[tokio::test]
async fn a_former_database_goes_with_the_profile_that_is_removed() {
    let installation = installed();
    drop(installation.open());
    std::fs::write(installation.files().former(), FORMER).unwrap();
    let profiles = installation.open();
    profiles.add(OTHER_AUTHOR).await.unwrap();

    profiles.remove(OTHER_AUTHOR).await.unwrap();
    assert!(installation.files().former().exists(), "of another account");
    profiles.remove(AUTHOR).await.unwrap();
    drop(profiles);

    assert_eq!(installation.stored(), ["app.db"]);
    assert!(installation.open().list().is_empty());
}

/// Told rather than done halfway: the profile would come back at the next start.
#[tokio::test]
async fn a_profile_whose_former_database_is_in_use_is_not_removed() {
    let installation = installed();
    drop(installation.open());
    let database = installation.files().former();
    std::fs::write(&database, FORMER).unwrap();
    let profiles = installation.open();
    let conn = journaled(&database);
    conn.query_row("SELECT COUNT(*) FROM mods", [], |_| Ok(()))
        .unwrap();

    assert!(matches!(
        profiles.remove(AUTHOR).await,
        Err(CoreError::Storage(_))
    ));
    assert_eq!(profiles.members(), [AUTHOR]);
    drop(conn);
    profiles.remove(AUTHOR).await.unwrap();
    drop(profiles);
    assert!(installation.open().list().is_empty());
}

/// It can neither be adopted nor bring anything back.
#[tokio::test]
async fn a_damaged_former_database_is_in_nobody_s_way() {
    let installation = Installation::new(NOW);
    let damaged = vec![7_u8; 8_192];
    std::fs::write(installation.files().former(), &damaged).unwrap();
    let profiles = installation.open();
    profiles.add(AUTHOR).await.unwrap();
    profiles.remove(AUTHOR).await.unwrap();
    drop(profiles);
    assert!(installation.open().list().is_empty());
    let kept = std::fs::read(installation.files().former()).unwrap();
    assert_eq!(kept, damaged);
}
