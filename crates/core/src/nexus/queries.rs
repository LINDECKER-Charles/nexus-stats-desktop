//! GraphQL documents. Values always travel as variables.

pub const ACCOUNT_BY_NAME: &str = "query AccountByName($name: String!) {
  account: userByName(name: $name) {
    name memberId avatar modCount uniqueModDownloads kudos views
  }
}";

pub const ACCOUNT_BY_ID: &str = "query AccountById($id: Int!) {
  account: user(id: $id) {
    name memberId avatar modCount uniqueModDownloads kudos views
  }
}";

pub const MODS_OF: &str = "query ModsOf($memberId: String!, $offset: Int!, $count: Int!) {
  mods(
    filter: { uploaderId: [{ value: $memberId, op: EQUALS }] }
    sort: [{ createdAt: { direction: DESC } }]
    offset: $offset
    count: $count
  ) {
    totalCount
    nodes {
      uid modId name version downloads endorsements adultContent createdAt updatedAt
      thumbnailUrl pictureUrl
      modCategory { name }
      game { name domainName }
    }
  }
}";

pub const MONTHLY_DOWNLOADS: &str = "query MonthlyDownloads($id: Int!, $page: Int!, $count: Int!) {
  user(id: $id) {
    modAnalyticsByMonth(page: $page, pageSize: $count) {
      nodes { month year totalDownloads uniqueDownloads }
      pageInfo { hasNextPage }
    }
  }
}";

pub const LATEST_ENDORSEMENTS: &str =
    "query LatestEndorsements($uid: ID!, $count: Int!, $before: String) {
  modEndorsers(modUid: $uid, last: $count, before: $before) {
    edges { endorsedAt node { name memberId avatar } }
    pageInfo { hasNextPage hasPreviousPage startCursor endCursor }
  }
}";

pub const ENDORSEMENTS_AFTER: &str =
    "query EndorsementsAfter($uid: ID!, $count: Int!, $after: String) {
  modEndorsers(modUid: $uid, first: $count, after: $after) {
    edges { endorsedAt node { name memberId avatar } }
    pageInfo { hasNextPage hasPreviousPage startCursor endCursor }
  }
}";

pub const EXTERNAL_VIDEO: &str = "query ExternalVideo($url: String!) {
  externalVideo(url: $url) { title thumbnailUrl }
}";
