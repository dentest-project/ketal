Feature: Show an organization
  Anyone can see an organization from its slug, with the issue trackers it uses.
  Members also see what they are allowed to do in it.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the organization "Acme Corporation"
    And Bob is a member of the organization "Acme Corporation"
    And the organization "Acme Corporation" uses these issue trackers:
      | issue tracker | api url                  | user identifier  | access token |
      | jira          | https://acme.example.com | bot@acme.example | secret       |

  Scenario: An administrator sees their permissions
    Given I am signed in as Alice
    When I want to show the organization with:
      | organization slug | acme-corporation |
    Then the answer contains:
      | name                          | Acme Corporation |
      | slug                          | acme-corporation |
      | permissions                   | admin            |
      | issue trackers' issue tracker | jira             |

  Scenario: A member without permissions can read the organization
    Given I am signed in as Bob
    When I want to show the organization with:
      | organization slug | acme-corporation |
    Then the answer contains:
      | permissions | read |

  Scenario: Someone outside of the organization has no permissions
    Given I am signed in as Charlie
    When I want to show the organization with:
      | organization slug | acme-corporation |
    Then the answer contains:
      | name        | Acme Corporation |
      | permissions | nothing          |

  Scenario: Someone who is not signed in sees the organization too
    Given I am not signed in
    When I want to show the organization with:
      | organization slug | acme-corporation |
    Then the answer contains:
      | name        | Acme Corporation |
      | permissions | nothing          |

  Scenario: No organization has this slug
    Given I am signed in as Alice
    When I want to show the organization with:
      | organization slug | globex |
    Then it fails because the organization does not exist
