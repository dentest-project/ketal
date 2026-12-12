Feature: List the tags of a project
  People allowed to read a project see its tags, by name.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And the project "Rocket" has the tag "urgent" coloured "#ff0000"
    And the project "Rocket" has the tag "backend" coloured "#0000ff"

  Scenario: A member lists the tags
    Given I am signed in as Alice
    When I want to list the project tags with:
      | project | Rocket |
    Then the answer lists:
      | name    | color   |
      | backend | #0000ff |
      | urgent  | #ff0000 |

  Scenario: People not allowed to read the project cannot see its tags
    Given I am signed in as Bob
    When I want to list the project tags with:
      | project | Rocket |
    Then it fails because I am not allowed to read the project

  Scenario: Someone who is not signed in sees the tags of a public project
    Given Alice created the public project "Open Rocket"
    And the project "Open Rocket" has the tag "docs" coloured "#00ff00"
    And I am not signed in
    When I want to list the project tags with:
      | project | Open Rocket |
    Then the answer lists:
      | name |
      | docs |

  Scenario: Someone who is not signed in cannot see the tags of a private project
    Given I am not signed in
    When I want to list the project tags with:
      | project | Rocket |
    Then it fails because I am not allowed to read the project
