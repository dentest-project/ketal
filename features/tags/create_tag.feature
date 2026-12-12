Feature: Create a tag
  People allowed to write in a project create coloured tags to classify its features.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read

  Scenario: Creating a tag
    Given I am signed in as Alice
    When I want to create a tag with:
      | project | Rocket  |
      | name    | urgent  |
      | color   | #ff0000 |
    Then the answer contains:
      | name  | urgent  |
      | color | #ff0000 |

  Scenario: Members who may only read cannot create tags
    Given I am signed in as Bob
    When I want to create a tag with:
      | project | Rocket  |
      | name    | urgent  |
      | color   | #ff0000 |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to create a tag with:
      | project | Rocket  |
      | name    | urgent  |
      | color   | #ff0000 |
    Then it fails because the project is archived
