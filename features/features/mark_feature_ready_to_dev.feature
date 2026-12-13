Feature: Mark a feature ready to dev
  People allowed to write in a project mark its draft features as ready to dev.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"

  Scenario: Marking a feature ready to dev
    Given I am signed in as Alice
    When I want to mark the feature ready to dev with:
      | feature | Sign up |
    Then the answer contains:
      | status | ready to dev |

  Scenario: Only draft features can become ready to dev
    Given the feature "Sign up" is live
    And I am signed in as Alice
    When I want to mark the feature ready to dev with:
      | feature | Sign up |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change the status of features
    Given I am signed in as Bob
    When I want to mark the feature ready to dev with:
      | feature | Sign up |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to mark the feature ready to dev with:
      | feature | Sign up |
    Then it fails because the project is archived
