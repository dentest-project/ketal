Feature: Reveal my pull token
  Members allowed to pull a project get a personal token to pull its features with.
  The token is created the first time it is revealed, then stays the same.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permissions write and pull
    And Charlie is a member of the project "Rocket" with the permission write

  Scenario: A member allowed to pull reveals their token
    Given I am signed in as Bob
    When I want to reveal my pull token with:
      | project | Rocket |
    Then the answer contains:
      | token | pull token 1 |

  Scenario: The token stays the same
    Given I am signed in as Bob
    When I want to reveal my pull token with:
      | project | Rocket |
    And I want to reveal my pull token with:
      | project | Rocket |
    Then the answer contains:
      | token | pull token 1 |

  Scenario: Members not allowed to pull have no token
    Given I am signed in as Charlie
    When I want to reveal my pull token with:
      | project | Rocket |
    Then it fails because I am not allowed to pull the project

  Scenario: People outside of the project have no token
    Given I am signed in as Alice
    When I want to reveal my pull token with:
      | project | Rocket |
    Then it fails because I am not allowed to pull the project
