Feature: Change the visibility of a project
  Project administrators decide who may read their project: everybody when it is public,
  the members of its organization when it is internal, only its members when it is private.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permissions write

  Scenario: An administrator makes the project public
    Given I am signed in as Alice
    When I want to change the project visibility with:
      | project    | Rocket |
      | visibility | public |
    Then the answer contains:
      | visibility | public |

  Scenario: A public project can be read by anybody
    Given Charlie is registered
    And I am signed in as Alice
    When I want to change the project visibility with:
      | project    | Rocket |
      | visibility | public |
    And Charlie wants to show the project with:
      | project slug | rocket |
    Then it succeeds

  Scenario: Members who do not administrate the project cannot change its visibility
    Given I am signed in as Bob
    When I want to change the project visibility with:
      | project    | Rocket |
      | visibility | public |
    Then it fails because I am not allowed to administrate the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to change the project visibility with:
      | project    | Rocket |
      | visibility | public |
    Then it fails because the project is archived
