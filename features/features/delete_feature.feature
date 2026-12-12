Feature: Delete a feature
  People allowed to write in a project delete its features.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Specs" contains the feature "Log in"

  Scenario: Deleting a feature
    Given I am signed in as Alice
    When I want to delete the feature with:
      | feature | Sign up |
    And I want to show the folder with:
      | folder | Specs |
    Then the answer contains:
      | features | Log in |

  Scenario: Members who may only read cannot delete features
    Given I am signed in as Bob
    When I want to delete the feature with:
      | feature | Sign up |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to delete the feature with:
      | feature | Sign up |
    Then it fails because the project is archived
