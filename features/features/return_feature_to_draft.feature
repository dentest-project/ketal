Feature: Return a feature to draft
  People allowed to write in a project return its live features to draft, to work on them again.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"

  Scenario: Returning a feature to draft
    Given the feature "Sign up" is live
    And I am signed in as Alice
    When I want to return the feature to draft with:
      | feature | Sign up |
    Then the answer contains:
      | status | draft |

  Scenario: Only live features can return to draft
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to return the feature to draft with:
      | feature | Sign up |
    Then it fails because the feature is not live

  Scenario: Members who may only read cannot change the status of features
    Given the feature "Sign up" is live
    And I am signed in as Bob
    When I want to return the feature to draft with:
      | feature | Sign up |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the feature "Sign up" is live
    And the project "Rocket" is archived
    And I am signed in as Alice
    When I want to return the feature to draft with:
      | feature | Sign up |
    Then it fails because the project is archived
