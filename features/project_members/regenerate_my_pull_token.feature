Feature: Regenerate my pull token
  Members allowed to pull a project replace their token, for instance when it leaked.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permissions write and pull
    And Charlie is a member of the project "Rocket" with the permission write

  Scenario: The token is replaced
    Given I am signed in as Bob
    When I want to reveal my pull token with:
      | project | Rocket |
    And I want to regenerate my pull token with:
      | project | Rocket |
    Then the answer contains:
      | token | pull token 2 |

  Scenario: The new token is the one revealed afterwards
    Given I am signed in as Bob
    When I want to regenerate my pull token with:
      | project | Rocket |
    And I want to reveal my pull token with:
      | project | Rocket |
    Then the answer contains:
      | token | pull token 1 |

  Scenario: Members not allowed to pull have no token
    Given I am signed in as Charlie
    When I want to regenerate my pull token with:
      | project | Rocket |
    Then it fails because I am not allowed to pull the project
