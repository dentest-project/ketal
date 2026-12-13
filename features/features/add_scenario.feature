Feature: Add a scenario
  People allowed to write in a project add scenarios at the end of its draft features.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"

  Scenario: Adding a scenario
    Given I am signed in as Alice
    When I want to add a scenario with:
      | feature | Sign up    |
      | title   | Signing in |
    Then the answer contains:
      | scenarios        | Signing up, Signing in |
      | scenarios' type  | regular, regular       |
      | scenarios' steps | nothing, nothing       |

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to add a scenario with:
      | feature | Sign up    |
      | title   | Signing in |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to add a scenario with:
      | feature | Sign up    |
      | title   | Signing in |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to add a scenario with:
      | feature | Sign up    |
      | title   | Signing in |
    Then it fails because the project is archived
