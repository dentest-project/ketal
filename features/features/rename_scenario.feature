Feature: Rename a scenario
  People allowed to write in a project rename the scenarios of its draft features.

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
    And "Specs" contains the feature "Sign in"
    And "Sign in" has the scenario "Signing in"

  Scenario: Renaming a scenario
    Given I am signed in as Alice
    When I want to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing up  |
      | title    | Registering |
    Then the answer contains:
      | scenarios | Registering |

  Scenario: Scenarios of another feature cannot be renamed
    Given I am signed in as Alice
    When I want to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing in  |
      | title    | Registering |
    Then it fails because the scenario does not exist

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing up  |
      | title    | Registering |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing up  |
      | title    | Registering |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing up  |
      | title    | Registering |
    Then it fails because the project is archived
