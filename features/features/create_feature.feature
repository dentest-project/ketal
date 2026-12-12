Feature: Create a feature
  People allowed to write in a project create features in its folders. A feature starts as a
  draft. Two features of the same folder cannot have the same title.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"

  Scenario: Creating a feature
    Given I am signed in as Alice
    When I want to create a feature with:
      | folder | Specs  |
      | title  | Log in |
    Then the answer contains:
      | title  | Log in |
      | slug   | log-in |
      | status | draft  |
      | folder | Specs  |

  Scenario: The folder already has a feature with this title
    Given I am signed in as Alice
    When I want to create a feature with:
      | folder | Specs   |
      | title  | Sign up |
    Then it fails because the feature already exists

  Scenario: Members who may only read cannot create features
    Given I am signed in as Bob
    When I want to create a feature with:
      | folder | Specs  |
      | title  | Log in |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to create a feature with:
      | folder | Specs  |
      | title  | Log in |
    Then it fails because the project is archived
